//! **The square ends of an opened shell's walls** (`crates/geom-brep/README.md`,
//! O4 *Opened*).
//!
//! A wall whose face leans the way that the opened face looks would end past
//! its own edge on the opened face, or would never come to it: the two run
//! smoothly together there, or the mouth narrows. It ends straight in from
//! that edge instead, on the strip that the face's normals sweep along it
//! ([`crate::square_end`]). Every other wall comes to the opened face first,
//! and ends on it. Which of the two it is has one reading: the sign of
//! `n·m`, for the wall's normal `n` and the opened face's `m` along the edge
//! ([`read`]).
//!
//! A strip's foot is the edge moved in by the thickness along the wall's
//! normal, `t·(n·m)` below a flat opened face. The hollow is offset first with
//! the opened face where it stands, as the flat mode offsets it, or, where a
//! wall does not come to it there, with it moved in as far as its deepest
//! foot, so that every kept face reaches it. How deep it goes shows in no
//! answer. Then its mouth is cut to where the walls end ([`cut`]): the edge under a strip goes to the strip's foot and the strip
//! stands on it, the edge under a flat end goes to the opened face, and what
//! is left of the hollow's face there lies in the opened face.
//!
//! **A corner of the mouth** is where the ends of two walls meet over the
//! hollow's edge between them. Where the two feet reach that edge at one
//! place, one vertex stands there. Where one is lower, the inner side of the
//! other wall runs on past the edge to the lower wall's strip, and ends on it
//! as far up as that other wall's own end. The same holds at a corner that
//! turns into the opening, where it is the ends that run on until they meet.

use std::collections::{BTreeMap, BTreeSet};

use geom::{Curve3, Surface};
use geom_brep::{
    EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve, implicit_outward_normal,
};
use geom_core::k_stats::one_sided;
use geom_core::{Point3, Size, SizedPass, Vec3, mid_param};

use super::*;
use crate::attach::{Rechart, Redescription};
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::null::NewVertexSide;
use crate::square_end::{EndEdge, NoSquareEnd, SquareEnd, square_end};

/// **Why a wall has no square end here that the kernel builds**
/// ([`ShellError::NoSquareEnd`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SquareEndBar {
    /// The mouth narrows at the wall along an edge that is neither straight
    /// nor a circle that the wall's surface turns with, so the end is a
    /// surface of no kind the kernel has.
    Edge,
    /// Three walls or more meet at a corner of the opening, and their ends
    /// stand at different heights there.
    Corner,
    /// Two walls lean differently at a corner of the opening, and what stands
    /// between their ends is bounded by a curve that the kernel does not cut.
    Curved,
    /// The wall's end is as wide as the opening, or its edge is shorter than
    /// what its neighbours' walls take of it.
    Short,
    /// The wall is on a round no larger than the wall is thick, so its end
    /// closes on the round's axis.
    Round,
    /// Another opened face shares an edge with this one.
    BesideOpen,
    /// The hollow's face at the opened one has a corner that the opened face
    /// has not, or an edge for two of its: a round wall's seam slid past a
    /// corner of it as the wall moved in.
    Slid,
}

/// How a wall ends beside an opened face.
#[derive(Clone, Debug)]
pub(super) enum End<T: Real> {
    /// On the opened face.
    Flat,
    /// On a strip that stands in from the edge.
    Strip(Strip<T>),
    /// There is no wall: the face beside it is opened too.
    Open,
}

/// The strip that a wall ends on.
#[derive(Clone, Debug)]
pub(super) struct Strip<T: Real> {
    end: SquareEnd<T>,
    /// The edge moved in along the wall's normal, at the edge's parameters.
    foot: Curve3<T>,
}

/// Every wall's end, by the edge it has with an opened face.
pub(super) struct Ends<T: Real> {
    by_edge: BTreeMap<EdgeKey, End<T>>,
    /// How far in the hollow's side of each opened face starts: its deepest
    /// strip, and nothing where it has none.
    depth: BTreeMap<FaceKey, T>,
    /// Whether a kept face is on the surface of an opened one. The two move as
    /// one, the whole thickness in.
    kept_beside: bool,
}

impl<T: Real> Ends<T> {
    /// Every wall ending on the opened face.
    pub(super) const fn flat() -> Self {
        Self {
            by_edge: BTreeMap::new(),
            depth: BTreeMap::new(),
            kept_beside: false,
        }
    }

    /// Whether the opened faces can be left where they stand while the hollow
    /// is offset.
    pub(super) fn stays(&self) -> bool {
        !self.kept_beside
    }

    /// Whether any wall ends on a strip.
    pub(super) fn any(&self) -> bool {
        !self.depth.is_empty()
    }

    pub(super) fn depth(&self, face: FaceKey) -> T {
        self.depth.get(&face).copied().unwrap_or_else(T::zero)
    }
}

/// What every step of the cut reads.
#[derive(Clone, Copy)]
pub(super) struct Site<'a, T: Real> {
    pub(super) operand: &'a Body<T>,
    pub(super) opened: &'a [FaceKey],
    pub(super) thickness: T,
    pub(super) band: Band,
    pub(super) tol: Tol,
}

impl<T: Decide> Site<'_, T> {
    fn sign(&self, read: ShellRead, length: T) -> Result<Sign, ShellError<T>> {
        decide(read, Margin::of(length), self.band).map_err(|source| ShellError::Escalated {
            source: source.erased(),
        })
    }

    fn apart(&self, a: Point3<T>, b: Point3<T>) -> Result<bool, ShellError<T>> {
        Ok(self.sign(ShellRead::EndsMeet, (a - b).norm())? != Sign::Zero)
    }
}

fn barred<T: Real>(face: FaceKey, wall: FaceKey, why: SquareEndBar) -> ShellError<T> {
    ShellError::NoSquareEnd { face, wall, why }
}

fn rim<T: Real>(face: FaceKey) -> impl Fn(EulerOpError) -> ShellError<T> {
    move |error| ShellError::Rim {
        face,
        error: error.from_driver(),
    }
}

fn start<T: Real>(body: &Body<T>, he: HeKey) -> VertexKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).start
}

fn edge_of<T: Real>(body: &Body<T>, he: HeKey) -> EdgeKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).edge
}

fn next_of<T: Real>(body: &Body<T>, he: HeKey) -> HeKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).next
}

/// Whether `he` runs the way its edge's curve does.
fn ahead<T: Real>(body: &Body<T>, he: HeKey) -> bool {
    proven(&body.edges, edge_of(body, he), EntityId::Edge).he_plus == he
}

fn mate_of<T: Real>(body: &Body<T>, he: HeKey) -> HeKey {
    let data = proven(&body.edges, edge_of(body, he), EntityId::Edge);
    if data.he_plus == he {
        data.he_minus
    } else {
        data.he_plus
    }
}

fn point<T: Decide>(body: &Body<T>, v: VertexKey) -> Point3<T> {
    body.resolve_vertex_point(v, crate::live::Proven)
}

fn loops_of<T: Real>(body: &Body<T>, face: FaceKey) -> Vec<LoopKey> {
    body.proven_face(face).record().loop_keys().collect()
}

fn surface_key<T: Real>(body: &Body<T>, face: FaceKey) -> crate::geometry::SurfaceKey {
    proven(&body.faces, face, EntityId::Face).surface
}

/// `cleared`, a reading of the walls' clearance with the faces of `opened` as
/// deep as their strips go, naming the opening where one of them has too
/// little under it.
pub(super) fn clear<T: Real>(
    cleared: Result<(), ShellError<T>>,
    opened: &[FaceKey],
) -> Result<(), ShellError<T>> {
    cleared.map_err(|error| match error {
        ShellError::WallClearance {
            face,
            other,
            gap,
            needed,
        } if opened.contains(&face) || opened.contains(&other) => {
            let (face, across) = if opened.contains(&face) {
                (face, other)
            } else {
                (other, face)
            };
            ShellError::OpeningShallow {
                face,
                across,
                gap,
                needed,
            }
        }
        error => error,
    })
}

// ---- Which end each wall has. ----

/// **The end of every wall beside an opened face**, in the square mode.
///
/// A strip starts below the opened face where `n·m` is above nothing, and
/// comes to its foot there where the foot is below it too: on a face that
/// falls away from the edge the moved wall can meet the face first. Where the
/// strip would start above the opened face the wall ends flat, whatever a
/// hollow face does farther in.
///
/// Both keep one value along a straight edge of a plane, a cylinder or a cone,
/// and along a circle that both faces turn with, and are read there once.
/// Along any other edge they are read at [`STATIONS`], as an edge's convexity
/// is (`geom_brep::dihedral`): the wall ends flat where none of them has a
/// strip, and is refused by name where one does, unless the edge is straight
/// and they have one normal.
///
/// The two ends are one where the band reads no length between them, and that
/// end is flat. The length is how far the strip's foot is below the opened
/// face: beside a flat one the two ends share the edge, and nowhere over the
/// wall's thickness are they farther apart. Where the band does not tell that
/// length from none, which end the wall has is undecided, and the opening
/// refuses.
pub(super) fn read<T: Decide + crate::props::AtRestPolicy>(
    site: &Site<'_, T>,
    solid_charts: &[(SolidKey, ChartGroups)],
) -> Result<Ends<T>, ShellError<T>> {
    let body = site.operand;
    let mut ends = Ends::<T>::flat();
    for &face in site.opened {
        if body.get_face(face).is_none() {
            return Err(ShellError::OpenFaceStale { face });
        }
        for he in body.proven_face(face).half_edges() {
            let wall = body.face_of_linked(mate_of(body, he));
            let edge = edge_of(body, he);
            if site.opened.contains(&wall) {
                ends.by_edge.insert(edge, End::Open);
                continue;
            }
            let end = match lowest_foot(site, (face, wall), he)? {
                None => End::Flat,
                Some(depth) => {
                    let strip = strip(site, (face, wall), he)?;
                    let held = ends.depth(face);
                    ends.depth.insert(face, held.max(depth));
                    End::Strip(strip)
                }
            };
            ends.by_edge.insert(edge, end);
        }
    }
    // The faces of one chart move as one, so they go in as far as the deepest.
    for (_, charts) in solid_charts {
        for (_, group) in charts.iter() {
            let (opened, kept): (Vec<_>, Vec<_>) =
                group.iter().partition(|f| site.opened.contains(f));
            if !opened.is_empty() && !kept.is_empty() {
                ends.kept_beside = true;
                (ends.depth).extend(opened.into_iter().map(|&face| (face, site.thickness)));
                continue;
            }
            let deepest = group.iter().filter_map(|f| ends.depth.get(f)).copied();
            if let Some(deepest) = deepest.reduce(T::max) {
                ends.depth.extend(group.iter().map(|&face| (face, deepest)));
            }
        }
    }
    Ok(ends)
}

/// How far `p` is off `surface`, positive on the side its chart normal points
/// to: `geom_brep::implicit_residual`, which on a round surface is `(ρ² −
/// R²)/2R` for a point `ρ` from its centre, taken back to `ρ − R`.
fn height<T: Decide>(surface: &geom::Surface<T>, p: Point3<T>) -> T {
    let form = geom_brep::implicit_residual(surface, p);
    let radius = match surface {
        geom::Surface::Sphere { radius, .. } | geom::Surface::Cylinder { radius, .. } => {
            radius.get()
        }
        geom::Surface::Torus { .. } | geom::Surface::Spindle { .. } => surface.revolved_radii().1,
        _ => return form,
    };
    let twice = form + form;
    twice / (T::one() + (T::one() + twice / radius).max(T::zero()).sqrt())
}

/// The steps between the places where a wall's lean is read along an edge that
/// neither face turns with.
// work-bound: unspendable — every step is read, and how finely turns on how many
const STATIONS: usize = 32;

/// How far below the opened face the wall's strip reaches along the edge of
/// `he`, a half-edge of that face, where it does.
fn lowest_foot<T: Decide + crate::props::AtRestPolicy>(
    site: &Site<'_, T>,
    (face, wall): (FaceKey, FaceKey),
    he: HeKey,
) -> Result<Option<T>, ShellError<T>> {
    let body = site.operand;
    let curve = body.stored_curve(edge_of(body, he)).map_err(rim(face))?;
    let (carrier, span) = (curve.carrier(), curve.params());
    let surface = |of| body.proven_face(of).expect_described();
    let [ours, theirs] = [face, wall].map(|of| body.proven_face(of).record().sense);
    // The wall's normal, and how far below the opened face the strip is where
    // it starts, for the length of the wall, and at its foot.
    let reads = |t: T| {
        let at = carrier.eval(t);
        let out = implicit_outward_normal(surface(face), ours, at).vec();
        let normal = implicit_outward_normal(surface(wall), theirs, at).vec();
        let foot = at - normal * site.thickness;
        let above = height(surface(face), foot);
        (
            normal,
            normal.dot(out) * site.thickness,
            -ours.signed(above),
        )
    };
    let middle = reads(mid_param(span.0, span.1));
    // Level with the opened face or above it the end is flat, so which of the
    // two it is is not asked.
    let below = |(_, starts, foot): (Vec3<T>, T, T)| starts.min(foot);
    let stands = |below: T| {
        let below = Margin::of(below.max(T::zero()));
        decide(ShellRead::StripStands, below, site.band)
            .map(|sign| sign == Sign::Positive)
            .map_err(|source| ShellError::SquareEndUndecided {
                face,
                wall,
                source: source.erased(),
            })
    };
    if turns_with(surface(face), carrier, site)? && turns_with(surface(wall), carrier, site)? {
        if !stands(below(middle))? {
            return Ok(None);
        }
        // A wall that runs smoothly into the opened face has its foot the
        // whole thickness in, and the two stay smooth only moved as one.
        let short = Margin::of(middle.2 - site.thickness);
        let why = "the foot is at its own depth, whether or not that is the whole thickness";
        let read = one_sided(ShellRead::StripStands, short, site.band, why);
        let whole = read.answers(SizedPass::Zero).is_some();
        return Ok(Some(if whole { site.thickness } else { middle.2 }));
    }
    let edge = || barred(face, wall, SquareEndBar::Edge);
    let along: Vec<_> = (0..=STATIONS)
        .map(|k| reads(T::station(span.0, span.1, k, STATIONS)))
        .collect();
    if !geom_brep::edge_nurbs::is_analytic(surface(face)) {
        let leans = along.iter().map(|at| at.1).reduce(T::max);
        return if stands(leans.unwrap_or_else(T::zero))? {
            Err(edge())
        } else {
            Ok(None)
        };
    }
    let depths = || along.iter().copied().map(below);
    let (Some(least), Some(most)) = (depths().reduce(T::min), depths().reduce(T::max)) else {
        unreachable!("an edge is read at its middle at least")
    };
    if !stands(most)? {
        return Ok(None);
    }
    let turns = along.iter().map(|at| (at.0 - middle.0).norm());
    let turns = turns.reduce(T::max).unwrap_or_else(T::zero);
    if carrier.as_line().is_none()
        || site.sign(ShellRead::CircleTurns, turns * site.thickness)? != Sign::Zero
        || !stands(least)?
    {
        return Err(edge());
    }
    Ok(along.iter().map(|at| at.2).reduce(T::max))
}

/// Whether the normal of `surface` keeps one angle to `carrier`'s frame along
/// it.
fn turns_with<T: Decide>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    site: &Site<'_, T>,
) -> Result<bool, ShellError<T>> {
    if carrier.as_line().is_some() {
        return Ok(matches!(
            surface,
            Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Cone { .. }
        ));
    }
    let Some(circle) = carrier.as_circle() else {
        return Ok(false);
    };
    match surface {
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. } => Ok(true),
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (a, b) = (frame.axis_unit().get(), circle.axis_unit().get());
            let r = circle.radius();
            Ok(
                site.sign(ShellRead::CircleTurns, a.cross(b).norm() * r)? == Sign::Zero
                    || site.sign(ShellRead::CircleTurns, a.dot(b) * r)? == Sign::Zero,
            )
        }
        Surface::EllipticCylinder { .. } | Surface::Nurbs(_) | Surface::Approx(_) => Ok(false),
    }
}

/// The strip of the wall `wall` along the edge of `he`, a half-edge of the
/// opened face `face`.
fn strip<T: Decide + crate::props::AtRestPolicy>(
    site: &Site<'_, T>,
    (face, wall): (FaceKey, FaceKey),
    he: HeKey,
) -> Result<Strip<T>, ShellError<T>> {
    let body = site.operand;
    let curve = body.stored_curve(edge_of(body, he)).map_err(rim(face))?;
    let (carrier, span) = (curve.carrier(), curve.params());
    let view = body.proven_face(wall);
    let (surface, sense) = (view.expect_described(), view.record().sense);
    let at = mid_param(span.0, span.1);
    let edge = EndEdge {
        carrier,
        at,
        along: ahead(body, mate_of(body, he)),
    };
    let end =
        square_end((surface, sense), &edge, site.thickness, site.band).map_err(
            |why| match why {
                NoSquareEnd::NoKind => barred(face, wall, SquareEndBar::Edge),
                NoSquareEnd::Undecided(source) => ShellError::Escalated { source },
            },
        )?;
    let normal = implicit_outward_normal(surface, sense, carrier.eval(at)).vec();
    let foot = carried(carrier, at, normal, site.thickness)
        .ok_or_else(|| barred(face, wall, SquareEndBar::Round))?;
    if let Some(circle) = foot.as_circle() {
        let held = site.sign(ShellRead::FootRound, circle.radius())?;
        if held != Sign::Positive {
            return Err(barred(face, wall, SquareEndBar::Round));
        }
    }
    Ok(Strip { end, foot })
}

/// `carrier` moved by `thickness` against the normal `normal` at its
/// parameter `at`, keeping its parameters: a line moves along, and a circle,
/// whose normal keeps one angle to its axis, moves along the axis and closes
/// in on it. `None` for a circle that closes past the axis, and for any other
/// curve.
fn carried<T: Decide>(
    carrier: &Curve3<T>,
    at: T,
    normal: Vec3<T>,
    thickness: T,
) -> Option<Curve3<T>> {
    if carrier.as_line().is_some() {
        return carrier.translated(-(normal * thickness));
    }
    let circle = carrier.as_circle()?;
    let axis = circle.axis_unit().get();
    let radial = -carrier.deriv2(at).normalize();
    let radius = Size::new(circle.radius() - normal.dot(radial) * thickness).ok()?;
    let moved = circle.translated(-(axis * (normal.dot(axis) * thickness)));
    Some(Curve3::Circle(moved.concentric(radius)))
}

// ---- The cut. ----

/// One wall's end face, on the hollow.
pub(super) struct EndFace {
    /// The strip's face.
    pub(super) face: FaceKey,
    /// The wall.
    pub(super) wall: FaceKey,
    /// The operand's edge that it stands in from.
    pub(super) edge: EdgeKey,
}

/// **A stretch that a mouth's outline shares with the opened face's**: a strip
/// stands in from it, and the two outlines run along each other there from end
/// to end.
pub(super) struct Stretch<T: Real> {
    /// The mouth's edge.
    pub(super) mouth: EdgeKey,
    /// The operand's.
    pub(super) edge: EdgeKey,
    /// Its two ends, as the operand's edge runs.
    pub(super) ends: [StretchStop<T>; 2],
    /// Whether another opened face is on the edge's other side, and no strip
    /// ([`super::beside`]).
    pub(super) between_open: bool,
}

/// Where a [`Stretch`] ends.
#[derive(Clone, Copy)]
pub(super) struct StretchStop<T: Real> {
    /// The mouth's vertex there.
    pub(super) vertex: VertexKey,
    pub(super) at: StretchEnd<T>,
}

/// Where a [`Stretch`] ends on the operand's edge.
#[derive(Clone, Copy)]
pub(super) enum StretchEnd<T: Real> {
    /// At the edge's own vertex.
    Corner(VertexKey),
    /// Inside it, at this parameter.
    Along(T),
}

/// **What the cut made**, in the hollow's keys, each entity with the operand's
/// that it comes from.
pub(super) struct Mouths<T: Real> {
    /// The mouth of each opened face, where it is not the hollow's own face
    /// there.
    pub(super) faces: BTreeMap<FaceKey, FaceKey>,
    pub(super) ends: Vec<EndFace>,
    /// Each stretch of a mouth's outline along the opened face's own.
    pub(super) shared: Vec<Stretch<T>>,
    /// Each edge of a mouth that a strip has past the end of its own edge, with
    /// that edge and that end.
    pub(super) past: Vec<(EdgeKey, EdgeKey, VertexKey)>,
    /// Each edge between two strips, by the corner that it leaves.
    pub(super) struts: Vec<(EdgeKey, VertexKey)>,
    /// Each edge that a lower strip has with the wall beside it, with the
    /// strip's own edge, the vertex at its upper end, and the corner over it.
    /// Beside another opened face it is with that face, and goes up to the
    /// corner itself, which is no vertex of the cut's own.
    pub(super) risers: Vec<(EdgeKey, EdgeKey, Option<VertexKey>, VertexKey)>,
    /// Every edge that the cut made, those above among them.
    pub(super) edges: BTreeSet<EdgeKey>,
    /// Every vertex that the cut made.
    pub(super) vertices: BTreeSet<VertexKey>,
}

impl<T: Real> Mouths<T> {
    fn none() -> Self {
        Self {
            faces: BTreeMap::new(),
            ends: Vec::new(),
            shared: Vec::new(),
            past: Vec::new(),
            struts: Vec::new(),
            risers: Vec::new(),
            edges: BTreeSet::new(),
            vertices: BTreeSet::new(),
        }
    }

    /// The mouth of the opened face `face`, on the hollow that `cells` is of.
    pub(super) fn of(&self, face: FaceKey, cells: &MovedCells) -> FaceKey {
        (self.faces.get(&face).copied()).unwrap_or_else(|| cells.moved_face(face))
    }
}

/// One edge of the hollow's face at an opened one.
struct Side<T: Real> {
    he: HeKey,
    edge: EdgeKey,
    wall: FaceKey,
    /// The operand's wall that `wall` is.
    of: FaceKey,
    strip: Option<Strip<T>>,
    /// Where the edge goes, at parameters near its own. `None` for an open
    /// conic, which is minted between its ends.
    line: Option<Curve3<T>>,
    /// The operand's edge, and its interval.
    outer: StatedCurve<T>,
    span: (T, T),
    /// Whether the mouth's loop runs the way the edge does.
    ahead: bool,
    /// Whether another opened face is there, and no wall.
    open: bool,
}

impl<T: Real> Side<T> {
    /// The edge's parameter at the corner the loop leaves it by, or comes to
    /// it by.
    fn near(&self, leaves: bool) -> T {
        if self.ahead == leaves {
            self.span.1
        } else {
            self.span.0
        }
    }
}

/// Where the ends beside one corner meet.
struct Corner<T: Real> {
    /// Where the hollow's edge there ends, or its edges.
    foot: Point3<T>,
    /// Where the higher end meets the lower strip, where the two stand at
    /// different heights.
    step: Option<Step<T>>,
    /// The operand's vertex.
    source: VertexKey,
    /// Whether a strip stands on each side.
    strips: bool,
}

struct Step<T: Real> {
    top: Point3<T>,
    /// Whether the lower end is the one before the corner.
    low_before: bool,
    /// The lower strip's edge's parameter at `top`, where the higher end is
    /// flat, and whether that is past the corner.
    along: Option<(T, bool)>,
    /// Beside another opened face, the edge from the corner itself in to the
    /// hollow.
    beside: Option<Beside<T>>,
}

/// **The edge that the two ends of one wall meet along**, at a corner between
/// the two opened faces that it ends at. They both start at the corner. Where
/// both are strips they hold the wall's normal there; where one is flat, the
/// other runs into the opened face that holds it. `low_before` of its [`Step`]
/// says that the wall comes before the corner.
#[derive(Clone)]
struct Beside<T: Real> {
    /// The two surfaces that it is between. `None` where it is straight.
    of: Option<[Surface<T>; 2]>,
    /// The edge of the one strip there, where the other end is flat.
    strip: Option<EdgeKey>,
    /// Whether the end at this mouth is a strip.
    here: bool,
}

/// One loop of a mouth.
struct Ring<T: Real> {
    face: FaceKey,
    sides: Vec<Side<T>>,
    /// The corner each side starts at.
    corners: Vec<Corner<T>>,
}

/// An edge of the hollow between two walls, cut or run on to a new end.
struct Reach<T: Real> {
    edge: EdgeKey,
    /// Whether the end is where the edge's curve starts.
    at_start: bool,
    /// The curve's parameter there. `None` where it has none to read, and the
    /// curve is minted between the edge's new ends.
    t: Option<T>,
}

/// The curve a made edge takes at the finish.
struct Laid<T: Real> {
    edge: EdgeKey,
    carrier: StatedCurve<T>,
    span: (T, T),
}

/// A strip's face, and the surface it takes: one chart for every strip of a
/// ring that names the same edge.
struct Worn<T: Real> {
    face: FaceKey,
    end: SquareEnd<T>,
    chart: EdgeKey,
}

/// **The hollow's mouths cut up to where the walls end** (module docs), at
/// every opened face that has a strip.
pub(super) fn cut<T: Decide + crate::props::AtRestPolicy>(
    hollow: &mut Body<T>,
    ends: &Ends<T>,
    cells: &MovedCells,
    solid_charts: &[(SolidKey, ChartGroups)],
    site: &Site<'_, T>,
) -> Result<Mouths<T>, ShellError<T>> {
    let mut made = Mouths::none();
    // ---- Read. Nothing is written before every corner is read. ----
    let mut rings: Vec<Ring<T>> = Vec::new();
    let mut reaches: Vec<Reach<T>> = Vec::new();
    let groups: Vec<Vec<FaceKey>> = solid_charts
        .iter()
        .flat_map(|(_, charts)| charts.iter())
        .map(|(_, group)| {
            let group = group.iter().copied();
            group.filter(|f| ends.depth.contains_key(f)).collect()
        })
        .filter(|group: &Vec<FaceKey>| !group.is_empty())
        .collect();
    if groups.is_empty() {
        return Ok(made);
    }
    if let Some(&face) = groups.iter().flatten().find(|&&f| cells.moved_face(f) != f) {
        return Err(barred(face, face, SquareEndBar::Slid));
    }
    let had_edges: BTreeSet<EdgeKey> = hollow.edges().map(|row| row.0).collect();
    let had_vertices: BTreeSet<VertexKey> = hollow.vertices().map(|row| row.0).collect();
    let faces = whole_mouths(hollow, &groups, site)?;
    for &face in &faces {
        for r#loop in loops_of(hollow, face) {
            let sides = cycle_of(hollow, r#loop)
                .into_iter()
                .map(|he| side((hollow, cells), face, he, ends, site))
                .collect::<Result<Vec<_>, _>>()?;
            let n = sides.len();
            let corners = (0..n)
                .map(|i| {
                    let before = &sides[(i + n - 1) % n];
                    if before.open || sides[i].open {
                        let pair = (before, &sides[i]);
                        let at = (face, faces.as_slice());
                        return corner_beside(
                            (hollow, cells),
                            at,
                            pair,
                            (ends, site),
                            &mut reaches,
                        );
                    }
                    corner(hollow, face, (before, &sides[i]), site, &mut reaches)
                })
                .collect::<Result<Vec<_>, _>>()?;
            rings.push(Ring {
                face,
                sides,
                corners,
            });
        }
    }
    // ---- No edge that stays names the hollow's face at an opening. ----
    for ring in &rings {
        let rim = rim(ring.face);
        for side in &ring.sides {
            let stored = hollow.stored_curve(side.edge).map_err(&rim)?;
            let spec = if faces.contains(&side.wall) {
                scaffold(stored.stored_carrier(), stored.params())
            } else {
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::chart(surface_key(hollow, side.wall)),
                    ..stored.restated_spec()
                }
            };
            hollow
                .set_edge_curve(side.edge, spec, site.tol)
                .map_err(&rim)?;
        }
    }
    for &face in &faces {
        let rim = rim(face);
        let pending = pending(hollow, face);
        hollow.set_face_surface(face, pending).map_err(&rim)?;
        // One face to a loop while the strips are cut from it.
        for ring in loops_of(hollow, face).into_iter().skip(1) {
            let pending = self::pending(hollow, face);
            hollow.mfkrh(ring, pending).map_err(&rim)?;
        }
    }
    // ---- The hollow's edges moved to where the walls end. ----
    let mut moves: Vec<(VertexKey, Point3<T>)> = Vec::new();
    let mut at_step: Vec<Vec<Option<Riser>>> = Vec::new();
    // Two mouths share the edge at a corner between them.
    let mut beside: BTreeMap<VertexKey, Riser> = BTreeMap::new();
    for ring in &rings {
        let n = ring.sides.len();
        let mut stepped = Vec::with_capacity(n);
        for (i, corner) in ring.corners.iter().enumerate() {
            let (before, after) = (ring.sides[(i + n - 1) % n].he, ring.sides[i].he);
            if let Some(&riser) = beside.get(&corner.source) {
                stepped.push(Some(Riser {
                    on_mouth: mate_of(hollow, riser.on_mouth),
                    laid: true,
                    ..riser
                }));
                continue;
            }
            moves.push((start(hollow, after), corner.foot));
            let Some(step) = &corner.step else {
                stepped.push(None);
                continue;
            };
            // The higher end's edge goes to the new vertex, and the edge up
            // to it is between the higher wall and the lower strip.
            let (he1, he2) = if step.low_before {
                (after, next_of(hollow, mate_of(hollow, after)))
            } else {
                (mate_of(hollow, before), after)
            };
            let up = hollow
                .mev_null(MevSite::Fan { he1, he2 }, NewVertexSide::Above)
                .map_err(rim(ring.face))?;
            let on_mouth = if step.low_before {
                up.he_plus
            } else {
                up.he_minus
            };
            moves.push((up.vertex, step.top));
            let low = if step.low_before { (i + n - 1) % n } else { i };
            let low = ring.sides[low].edge;
            let riser = Riser {
                edge: up.edge,
                on_mouth,
                laid: false,
            };
            match &step.beside {
                None => (made.risers).push((up.edge, low, Some(up.vertex), corner.source)),
                Some(at) => {
                    beside.insert(corner.source, riser);
                    match at.strip {
                        Some(strip) => made.risers.push((up.edge, strip, None, corner.source)),
                        None => made.struts.push((up.edge, corner.source)),
                    }
                }
            }
            stepped.push(Some(riser));
        }
        at_step.push(stepped);
    }
    for (vertex, at) in moves {
        if hollow.move_vertices(&[vertex], at).is_none() {
            unreachable!("{vertex:?} was read on the hollow's mouth, or made there")
        }
    }
    lay_reaches(hollow, &faces, &reaches, site)?;
    let mut laid: Vec<Laid<T>> = Vec::new();
    for ring in &rings {
        lay_sides(hollow, (ring, &faces), site, &mut laid)?;
    }
    // ---- The strips. ----
    let mut worn: Vec<Worn<T>> = Vec::new();
    let mut mouth_of: BTreeMap<FaceKey, FaceKey> = BTreeMap::new();
    for (ring, stepped) in rings.iter().zip(&at_step) {
        let mouth = strips(
            hollow,
            (ring, stepped),
            site,
            (&mut made, &mut worn, &mut laid),
        )?;
        // The first loop of each face is its outer boundary.
        match mouth_of.get(&ring.face) {
            None => {
                mouth_of.insert(ring.face, mouth);
            }
            Some(&outer) => {
                hollow.kfmrh(outer, mouth).map_err(rim(ring.face))?;
            }
        }
    }
    // Every opened face of a mouth names it.
    for group in &groups {
        let Some(&mouth) = group.iter().find_map(|face| mouth_of.get(face)) else {
            unreachable!("each group has its mouth cut")
        };
        for &face in group {
            mouth_of.entry(face).or_insert(mouth);
        }
    }
    made.faces = mouth_of;
    finish(hollow, &faces, &made, (worn, laid), site)?;
    let edges = hollow.edges().map(|row| row.0);
    made.edges = edges.filter(|edge| !had_edges.contains(edge)).collect();
    let vertices = hollow.vertices().map(|row| row.0);
    made.vertices = vertices.filter(|at| !had_vertices.contains(at)).collect();
    Ok(made)
}

/// The hollow's faces at the opened ones, one face where opened faces of one
/// surface share an edge: no wall stands there, and the mouth runs across it.
/// Each is kept under the first of its opened faces.
fn whole_mouths<T: Decide>(
    hollow: &mut Body<T>,
    groups: &[Vec<FaceKey>],
    site: &Site<'_, T>,
) -> Result<Vec<FaceKey>, ShellError<T>> {
    let mut faces = Vec::new();
    for group in groups {
        if interior_edges(hollow, group).is_empty() {
            faces.extend(group);
            continue;
        }
        let whole = canonicalize_chart(
            hollow,
            group,
            false,
            site.band,
            &mut ShellRetired::default(),
        );
        faces.push(whole.map_err(|error| match error {
            ShellError::OpenFaceRimNotExpressible { .. } => {
                barred(group[0], group[0], SquareEndBar::BesideOpen)
            }
            error => error,
        })?);
    }
    Ok(faces)
}

/// A slot for a surface that the finish states, on `face`'s side.
fn pending<T: Real>(body: &Body<T>, face: FaceKey) -> FaceSurface<T> {
    FaceSurface::Pending {
        sense: proven(&body.faces, face, EntityId::Face).sense,
    }
}

/// The side that `he`, a half-edge of the hollow's face at the opened `face`,
/// is on.
fn side<T: Decide + crate::props::AtRestPolicy>(
    (hollow, cells): (&Body<T>, &MovedCells),
    face: FaceKey,
    he: HeKey,
    ends: &Ends<T>,
    site: &Site<'_, T>,
) -> Result<Side<T>, ShellError<T>> {
    let edge = edge_of(hollow, he);
    let wall = hollow.face_of_linked(mate_of(hollow, he));
    let of = cells.face(wall);
    // Every edge and corner here is the operand's under its own key, or the
    // ends read on the operand's say nothing of it.
    let corner = start(hollow, he);
    if cells.edge(edge) != EdgeOrigin::Edge(edge)
        || cells.vertex(corner) != VertexOrigin::Vertex(corner)
    {
        return Err(barred(face, of, SquareEndBar::Slid));
    }
    let outer = site.operand.stored_curve(edge).map_err(rim(face))?;
    let (strip, line) = match ends.by_edge.get(&edge) {
        // Both faces are the operand's there, and so is the edge.
        Some(End::Open) => (None, Some(outer.carrier().clone())),
        Some(End::Strip(strip)) => (Some(strip.clone()), Some(strip.foot.clone())),
        Some(End::Flat) => (None, flat_line(hollow, face, edge, (wall, of), site)?),
        None => unreachable!("{edge:?} is an edge of an opened face, and each has its end read"),
    };
    Ok(Side {
        he,
        edge,
        wall,
        of,
        strip,
        line,
        outer: outer.stored_carrier().clone(),
        span: outer.params(),
        ahead: ahead(hollow, he),
        open: matches!(ends.by_edge.get(&edge), Some(End::Open)),
    })
}

/// Where the inner side of the wall `wall`, which ends flat, meets the opened
/// face; `None` for an open conic.
fn flat_line<T: Decide + crate::props::AtRestPolicy>(
    hollow: &Body<T>,
    face: FaceKey,
    edge: EdgeKey,
    (wall, of): (FaceKey, FaceKey),
    site: &Site<'_, T>,
) -> Result<Option<Curve3<T>>, ShellError<T>> {
    use crate::offset_derive::SectionVerdict;
    let curve = hollow.stored_curve(edge).map_err(rim(face))?;
    let (old, span) = (curve.carrier(), curve.params());
    let inner = hollow.proven_face(wall).expect_described();
    let opened = site.operand.proven_face(face).expect_described();
    let region =
        geom_brep::Reach::of_span(old, span).map_err(|_| barred(face, of, SquareEndBar::Curved))?;
    let section = crate::offset_derive::section_near(
        T::section_lane(),
        (inner, opened),
        (old, span),
        &region,
        geom_brep::edge_extent_inf(old, span.0, span.1),
        site.band,
    );
    match section {
        // Its arc is over the edge's reach, and not between the mouth's corners.
        Ok(Ok(Curve3::Nurbs(_))) if plane_and_cone([inner, opened]).is_some() => Ok(None),
        Ok(Ok(line)) => Ok(Some(line)),
        Ok(Err(SectionVerdict::OpenConic { .. })) => Ok(None),
        Ok(Err(SectionVerdict::NoBranch)) => Err(barred(face, of, SquareEndBar::Short)),
        Ok(Err(_)) => Err(barred(face, of, SquareEndBar::Curved)),
        Err(source) => Err(ShellError::Escalated { source }),
    }
}

/// The corner between two neighbouring sides, and what it asks of the
/// hollow's edges that end there.
///
/// Each place is where three surfaces meet, two walls' inner sides and an end
/// or two ends and an inner side, and is read as the root of one of them on
/// the curve that the other two are known to share: an end's own foot or edge,
/// or the opened face's line with a wall.
fn corner<T: Decide + crate::props::AtRestPolicy>(
    hollow: &Body<T>,
    face: FaceKey,
    (before, after): (&Side<T>, &Side<T>),
    site: &Site<'_, T>,
    reaches: &mut Vec<Reach<T>>,
) -> Result<Corner<T>, ShellError<T>> {
    let source = start(hollow, after.he);
    let short = |wall| barred(face, wall, SquareEndBar::Short);
    // The hollow's edges between walls that end here, from the later wall
    // round to the earlier.
    let mut kept = Vec::new();
    let mut spoke = next_of(hollow, mate_of(hollow, after.he));
    while spoke != mate_of(hollow, before.he) {
        kept.push(spoke);
        spoke = next_of(hollow, mate_of(hollow, spoke));
    }
    let inner = |side: &Side<T>| hollow.proven_face(side.wall).expect_described();
    // Where a side's own line comes to the inner side of the wall across the
    // corner.
    type Met<T> = Result<Option<Point3<T>>, ShellError<T>>;
    let across = |of: &Side<T>, other: &Side<T>, leaves: bool| -> Met<T> {
        let Some(line) = &of.line else {
            return Ok(None);
        };
        let t = root(inner(other), (line, of.near(leaves)), (line, of.span), site)?;
        Ok(t.map(|t| line.eval(t)))
    };
    let strips = before.strip.is_some() && after.strip.is_some();
    let level = |foot: Point3<T>, reaches: &mut Vec<Reach<T>>| {
        for &he in &kept {
            reaches.push(hold(hollow, (face, after.of), he, foot, site)?);
        }
        Ok(Corner {
            foot,
            step: None,
            source,
            strips,
        })
    };
    let low_before = match (&before.strip, &after.strip) {
        (None, None) => {
            // Two walls that touch share no place that either's line reads,
            // and the edge between them has it.
            let opened = site.operand.proven_face(face).expect_described();
            let mut foot = None;
            if let Some(&spoke) = kept.first() {
                let edge = edge_of(hollow, spoke);
                let curve = hollow.stored_curve(edge).map_err(rim(face))?;
                let (carrier, span) = (curve.carrier(), curve.params());
                let near = if ahead(hollow, spoke) { span.0 } else { span.1 };
                let t = root(opened, (carrier, near), (carrier, span), site)?;
                foot = t.map(|t| carrier.eval(t));
            }
            if foot.is_none() && kept.is_empty() && before.wall == after.wall {
                foot = (before.line.as_ref()).map(|line| line.eval(before.near(true)));
            }
            for (of, other, leaves) in [(before, after, true), (after, before, false)] {
                if foot.is_none() {
                    foot = across(of, other, leaves)?;
                }
            }
            return level(foot.ok_or_else(|| short(after.of))?, reaches);
        }
        // The opened face is the highest that an end stands.
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (Some(b), Some(a)) => {
            let feet = (
                b.foot.eval(before.near(true)),
                a.foot.eval(after.near(false)),
            );
            if !site.apart(feet.0, feet.1)? {
                return level(feet.0, reaches);
            }
            // Of the places where the two feet come to the edge between the
            // walls, the lower is the farther in.
            let Some(&spoke) = kept.first() else {
                return Err(barred(face, after.of, SquareEndBar::Corner));
            };
            let curve = hollow
                .stored_curve(edge_of(hollow, spoke))
                .map_err(rim(face))?;
            let (carrier, span) = (curve.carrier(), curve.params());
            let inward = if ahead(hollow, spoke) {
                carrier.deriv(span.0)
            } else {
                -carrier.deriv(span.1)
            };
            let (Some(b), Some(a)) = (across(before, after, true)?, across(after, before, false)?)
            else {
                return Err(short(after.of));
            };
            match site.sign(ShellRead::DeeperEnd, (b - a).dot(inward.normalize()))? {
                Sign::Zero => return level(b, reaches),
                Sign::Positive => true,
                Sign::Negative => false,
            }
        }
    };
    let &[spoke] = kept.as_slice() else {
        return Err(barred(face, after.of, SquareEndBar::Corner));
    };
    let (low, high) = if low_before {
        (before, after)
    } else {
        (after, before)
    };
    let Some(strip) = &low.strip else {
        unreachable!("the lower of two ends is a strip")
    };
    let foot = across(low, high, low_before)?.ok_or_else(|| short(low.of))?;
    reaches.push(hold(hollow, (face, after.of), spoke, foot, site)?);
    // The higher end's inner edge runs on to the lower strip, and ends there.
    let (top, along) = if high.strip.is_some() {
        let Some(line) = &high.line else {
            unreachable!("a strip's foot is its edge moved in")
        };
        let from = high.near(!low_before);
        let t = root(&strip.end.surface, (line, from), (line, high.span), site)?;
        (line.eval(t.ok_or_else(|| short(high.of))?), None)
    } else {
        // The strip meets the opened face along the edge that it stands in
        // from.
        let outer = low.outer.curve();
        let from = low.near(low_before);
        let t = root(inner(high), (outer, from), (outer, low.span), site)?;
        let t = t.ok_or_else(|| short(high.of))?;
        let run = (t - from) * outer.deriv(from).norm();
        // The edge's own side of its corner.
        let inside = if low.ahead == low_before { -run } else { run };
        let past = match site.sign(ShellRead::EndRunsOn, inside)? {
            Sign::Positive => false,
            Sign::Negative => true,
            Sign::Zero => return Err(short(low.of)),
        };
        (outer.eval(t), Some((t, past)))
    };
    Ok(Corner {
        foot,
        step: Some(Step {
            top,
            low_before,
            along,
            beside: None,
        }),
        source,
        strips,
    })
}

/// [`corner`] beside another opened face.
///
/// Between two such faces the corner is the operand's own, which no wall
/// covers. At a wall's end the other opened face has an end of that wall too,
/// and the two meet there ([`Beside`]). Two flat ones share a piece of the
/// edge between the opened faces, up to where the wall's inner side crosses
/// it.
fn corner_beside<T: Decide + crate::props::AtRestPolicy>(
    (hollow, cells): (&Body<T>, &MovedCells),
    (face, mouths): (FaceKey, &[FaceKey]),
    (before, after): (&Side<T>, &Side<T>),
    (ends, site): (&Ends<T>, &Site<'_, T>),
    reaches: &mut Vec<Reach<T>>,
) -> Result<Corner<T>, ShellError<T>> {
    let source = start(hollow, after.he);
    let mut kept = Vec::new();
    let mut spoke = next_of(hollow, mate_of(hollow, after.he));
    while spoke != mate_of(hollow, before.he) {
        kept.push(spoke);
        spoke = next_of(hollow, mate_of(hollow, spoke));
    }
    let sides_of = |he| [he, mate_of(hollow, he)].map(|he| hollow.face_of_linked(he));
    let mut run_to = |he: HeKey, wall: FaceKey, foot: Point3<T>| {
        // One at another mouth is a side of that, and is laid with it.
        if sides_of(he).iter().all(|side| !mouths.contains(side)) {
            reaches.push(hold(hollow, (face, wall), he, foot, site)?);
        }
        Ok::<(), ShellError<T>>(())
    };
    let made = |foot, step| Corner {
        foot,
        step,
        source,
        strips: false,
    };
    let (wall, opened, low_before) = match (before.open, after.open) {
        (true, true) => {
            let foot = point(site.operand, source);
            for &he in &kept {
                let mut walls = sides_of(he).into_iter().map(|side| cells.face(side));
                if walls.any(|side| !site.opened.contains(&side)) {
                    return Err(barred(face, after.of, SquareEndBar::Corner));
                }
                run_to(he, after.of, foot)?;
            }
            return Ok(made(foot, None));
        }
        (false, _) => (before, after, true),
        (true, false) => (after, before, false),
    };
    let short = || barred(face, wall.of, SquareEndBar::Short);
    let &[spoke] = kept.as_slice() else {
        return Err(barred(face, wall.of, SquareEndBar::Corner));
    };
    let edge = edge_of(hollow, spoke);
    if cells.edge(edge) != EdgeOrigin::Edge(edge) {
        return Err(barred(face, wall.of, SquareEndBar::Slid));
    }
    let there = match ends.by_edge.get(&edge) {
        Some(End::Strip(strip)) => Some(strip),
        _ => None,
    };
    let surface = |of| site.operand.proven_face(of).expect_described();
    let outer = site.operand.stored_curve(edge).map_err(rim(face))?;
    let data = proven(&site.operand.edges, edge, EntityId::Edge);
    let near = if start(site.operand, data.he_plus) == source {
        outer.params().0
    } else {
        outer.params().1
    };
    // Where the foot of the strip `of` comes to the other opened face.
    let comes_to = |other: FaceKey, foot: &Curve3<T>, near: T, span: (T, T)| {
        let t = root(surface(other), (foot, near), (foot, span), site)?;
        t.map(|t| foot.eval(t)).ok_or_else(short)
    };
    let from = wall.near(low_before);
    let (foot, beside) = match (&wall.strip, there) {
        (None, None) => {
            let carrier = opened.outer.curve();
            let from = opened.near(!low_before);
            let inner = hollow.proven_face(wall.wall).expect_described();
            let t = root(inner, (carrier, from), (carrier, opened.span), site)?;
            (carrier.eval(t.ok_or_else(short)?), None)
        }
        (Some(here), Some(_)) => {
            let beside = Beside {
                of: None,
                strip: None,
                here: true,
            };
            (here.foot.eval(from), Some(beside))
        }
        (Some(here), None) => {
            let beside = Beside {
                of: Some([here.end.surface.clone(), surface(opened.of).clone()]),
                strip: Some(wall.edge),
                here: true,
            };
            let foot = comes_to(opened.of, &here.foot, from, wall.span)?;
            (foot, Some(beside))
        }
        (None, Some(there)) => {
            let beside = Beside {
                of: Some([there.end.surface.clone(), surface(face).clone()]),
                strip: Some(edge),
                here: false,
            };
            let foot = comes_to(face, &there.foot, near, outer.params())?;
            (foot, Some(beside))
        }
    };
    run_to(spoke, wall.of, foot)?;
    let step = beside.map(|beside| Step {
        top: point(site.operand, source),
        low_before,
        along: None,
        beside: Some(beside),
    });
    Ok(made(foot, step))
}

/// The hollow's edge of `he`, which ends at the mouth, run to `to`; refused
/// where it does not hold it.
fn hold<T: Decide + crate::props::AtRestPolicy>(
    hollow: &Body<T>,
    (face, wall): (FaceKey, FaceKey),
    he: HeKey,
    to: Point3<T>,
    site: &Site<'_, T>,
) -> Result<Reach<T>, ShellError<T>> {
    let edge = edge_of(hollow, he);
    let curve = hollow.stored_curve(edge).map_err(rim(face))?;
    let at_start = ahead(hollow, he);
    let (t0, t1) = curve.params();
    let near = if at_start { t0 } else { t1 };
    // A spline has no parameter to read a point at. It keeps its end where
    // that is the point, and is otherwise minted between its new ends.
    let t = match curve.carrier().param_near(to, near) {
        None if !site.apart(curve.carrier().eval(near), to)? => Some(near),
        t => t,
    };
    if let Some(t) = t
        && site.apart(curve.carrier().eval(t), to)?
    {
        return Err(barred(face, wall, SquareEndBar::Corner));
    }
    Ok(Reach { edge, at_start, t })
}

/// Where `carrier` crosses `surface` near `near`, read on the edge `on`.
fn root<T: Decide + crate::props::AtRestPolicy>(
    surface: &Surface<T>,
    (carrier, near): (&Curve3<T>, T),
    on: (&Curve3<T>, (T, T)),
    site: &Site<'_, T>,
) -> Result<Option<T>, ShellError<T>> {
    crate::offset_derive::analytic_root(surface, carrier, near, on, site.band)
        .map(Result::ok)
        .map_err(|source| ShellError::Escalated { source })
}

/// `pair` as a plane and a cone, given in either order.
fn plane_and_cone<T: Real>(pair: [&Surface<T>; 2]) -> Option<(&Surface<T>, &Surface<T>)> {
    match pair {
        [plane @ Surface::Plane { .. }, cone @ Surface::Cone(_)]
        | [cone @ Surface::Cone(_), plane @ Surface::Plane { .. }] => Some((plane, cone)),
        _ => None,
    }
}

/// The open conic that a plane and a cone, `pair` in either order, share from
/// `from` to `to`. `None` for any other pair or section.
fn open_conic<T: Decide>(
    pair: [&Surface<T>; 2],
    (from, to): (Point3<T>, Point3<T>),
    site: &Site<'_, T>,
) -> Option<(StatedCurve<T>, (T, T))> {
    let (plane, cone) = plane_and_cone(pair)?;
    let chord = EdgeCurveSpec::line_between(from, to);
    let reach =
        geom_brep::Reach::of_span(chord.carrier.curve(), (chord.param_start, chord.param_end));
    let section = geom_brep::plane_cone_section(plane, cone, &reach.ok()?, site.band);
    let geom_brep::PlaneConeSection::OpenConic(section) = section.ok()? else {
        return None;
    };
    let branch = section.branch_at(from, site.band).ok()?;
    let curve = branch.arc(from, to, site.band).ok()?;
    let Curve3::Nurbs(arc) = &curve else {
        return None;
    };
    let span = arc.knot_values().domain();
    Some((StatedCurve::new(curve), span))
}

/// Where the ends of `edge` stand.
fn ends_of<T: Decide>(body: &Body<T>, edge: EdgeKey) -> (Point3<T>, Point3<T>) {
    let data = proven(&body.edges, edge, EntityId::Edge);
    let [a, b] = [data.he_plus, data.he_minus].map(|he| point(body, start(body, he)));
    (a, b)
}

/// Every hollow's edge that a mouth's corner is on, run to its new ends.
fn lay_reaches<T: Decide + crate::props::AtRestPolicy>(
    hollow: &mut Body<T>,
    faces: &[FaceKey],
    reaches: &[Reach<T>],
    site: &Site<'_, T>,
) -> Result<(), ShellError<T>> {
    let mut by_edge: BTreeMap<EdgeKey, Vec<&Reach<T>>> = BTreeMap::new();
    for reach in reaches {
        by_edge.entry(reach.edge).or_default().push(reach);
    }
    for (edge, reaches) in by_edge {
        let face = faces[0];
        let mut spec = hollow
            .stored_curve(edge)
            .map_err(rim(face))?
            .restated_spec();
        let data = proven(&hollow.edges, edge, EntityId::Edge);
        let sides = [data.he_plus, data.he_minus].map(|he| hollow.face_of_linked(he));
        let ran =
            spec.carrier.curve().eval(spec.param_end) - spec.carrier.curve().eval(spec.param_start);
        for reach in &reaches {
            match reach.t {
                Some(t) if reach.at_start => spec.param_start = t,
                Some(t) => spec.param_end = t,
                None => {}
            }
        }
        let run = if reaches.iter().all(|reach| reach.t.is_some()) {
            let run = spec.param_end - spec.param_start;
            run * spec.carrier.curve().deriv(spec.param_start).norm()
        } else {
            let ends = ends_of(hollow, edge);
            let walls = sides.map(|f| hollow.proven_face(f).expect_described());
            let (carrier, span) = open_conic(walls, ends, site)
                .ok_or_else(|| barred(face, sides[0], SquareEndBar::Curved))?;
            spec.carrier = carrier;
            (spec.param_start, spec.param_end) = span;
            (ends.1 - ends.0).dot(ran.normalize())
        };
        if site.sign(ShellRead::EndRunsOn, run)? != Sign::Positive {
            return Err(barred(face, sides[0], SquareEndBar::Short));
        }
        // Its description says where its middle is, and reads its ends.
        if !matches!(spec.description, EdgeDescriptionSpec::Chart { .. }) {
            let of = sides.map(|f| {
                (
                    surface_key(hollow, f),
                    hollow.proven_face(f).expect_described(),
                )
            });
            let along = (spec.carrier.curve(), (spec.param_start, spec.param_end));
            spec.description =
                super::outline::of_pair(hollow, (edge, sides), of, along, site.band)?;
        }
        hollow
            .set_edge_curve(edge, spec, site.tol)
            .map_err(rim(face))?;
    }
    Ok(())
}

/// Each edge of a ring on the line where its wall ends, and each riser.
fn lay_sides<T: Decide + crate::props::AtRestPolicy>(
    hollow: &mut Body<T>,
    (ring, mouths): (&Ring<T>, &[FaceKey]),
    site: &Site<'_, T>,
    laid: &mut Vec<Laid<T>>,
) -> Result<(), ShellError<T>> {
    for side in &ring.sides {
        let ends = ends_of(hollow, side.edge);
        let short = || barred(ring.face, side.of, SquareEndBar::Short);
        let (carrier, span, run) = if let Some(line) = &side.line {
            let at = |p, near| line.param_near(p, near).unwrap_or(near);
            let span = (at(ends.0, side.span.0), at(ends.1, side.span.1));
            let run = (span.1 - span.0) * line.deriv(span.0).norm();
            (StatedCurve::new(line.clone()), span, run)
        } else {
            let inner = hollow.proven_face(side.wall).expect_described();
            let opened = site.operand.proven_face(ring.face).expect_described();
            let (carrier, span) = open_conic([inner, opened], ends, site)
                .ok_or_else(|| barred(ring.face, side.of, SquareEndBar::Curved))?;
            let outer = side.outer.curve();
            let ran = outer.eval(side.span.1) - outer.eval(side.span.0);
            (carrier, span, (ends.1 - ends.0).dot(ran.normalize()))
        };
        if site.sign(ShellRead::EndRunsOn, run)? != Sign::Positive {
            return Err(short());
        }
        let spec = if mouths.contains(&side.wall) {
            let spec = scaffold(&carrier, span);
            laid.push(Laid {
                edge: side.edge,
                carrier,
                span,
            });
            spec
        } else {
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart(surface_key(hollow, side.wall)),
                carrier,
                param_start: span.0,
                param_end: span.1,
            }
        };
        hollow
            .set_edge_curve(side.edge, spec, site.tol)
            .map_err(rim(ring.face))?;
    }
    Ok(())
}

/// A riser that [`cut`] made at a corner.
#[derive(Clone, Copy)]
struct Riser {
    edge: EdgeKey,
    /// Its half-edge on the mouth.
    on_mouth: HeKey,
    /// Whether another ring has it too, and gives it its curve.
    laid: bool,
}

/// The strips of one ring cut from the hollow's face, whose key is left with
/// the mouth's face. Returns that face.
#[allow(clippy::too_many_lines)]
fn strips<T: Decide + crate::props::AtRestPolicy>(
    hollow: &mut Body<T>,
    (ring, stepped): (&Ring<T>, &[Option<Riser>]),
    site: &Site<'_, T>,
    (made, worn, laid): (&mut Mouths<T>, &mut Vec<Worn<T>>, &mut Vec<Laid<T>>),
) -> Result<FaceKey, ShellError<T>> {
    let rim = rim(ring.face);
    let n = ring.sides.len();
    let end_of = |i: usize| ring.sides[i].strip.as_ref().map(|s| &s.end);
    // Neighbouring strips of one surface, by the first side of each run.
    let joins = |i: usize| {
        ring.corners[i].strips
            && one_surface(site.operand, &ring.sides[(i + n - 1) % n], &ring.sides[i])
    };
    let first = (0..n).find(|&i| !joins(i)).unwrap_or(0);
    let mut charts = vec![first; n];
    for i in (1..n).map(|k| (first + k) % n) {
        charts[i] = if joins(i) { charts[(i + n - 1) % n] } else { i };
    }
    // For each corner, the half-edge that the strip after it starts at, and
    // the one that the strip before it stops short of.
    let mut starts: Vec<HeKey> = Vec::with_capacity(n);
    let mut stops: Vec<HeKey> = Vec::with_capacity(n);
    for (i, corner) in ring.corners.iter().enumerate() {
        let after = ring.sides[i].he;
        let (first, next) = match (&corner.step, stepped[i]) {
            (Some(step), Some(riser)) if step.beside.is_some() => {
                if let (Some(at), false) = (&step.beside, riser.laid) {
                    let up = match &at.of {
                        None => chord(hollow, riser.edge),
                        Some([a, b]) => {
                            let wall = if step.low_before { (i + n - 1) % n } else { i };
                            let of = (ring.face, ring.sides[wall].of);
                            between(hollow, riser.edge, (a, b), of, site)?
                        }
                    };
                    let spec = scaffold(&up.carrier, up.span);
                    hollow
                        .set_edge_curve(riser.edge, spec, site.tol)
                        .map_err(&rim)?;
                    laid.push(up);
                }
                match &step.beside {
                    Some(at) if at.here && !step.low_before => (riser.on_mouth, riser.on_mouth),
                    _ => (after, after),
                }
            }
            (
                Some(step),
                Some(Riser {
                    edge: riser,
                    on_mouth: he,
                    ..
                }),
            ) => {
                let (low, high) = if step.low_before {
                    ((i + n - 1) % n, i)
                } else {
                    (i, (i + n - 1) % n)
                };
                let Some(low) = end_of(low) else {
                    unreachable!("the lower of two ends is a strip")
                };
                let high = &ring.sides[high];
                let inner = hollow.proven_face(high.wall).expect_described().clone();
                let up = between(
                    hollow,
                    riser,
                    (&low.surface, &inner),
                    (ring.face, high.of),
                    site,
                )?;
                let spec = EdgeCurveSpec {
                    description: EdgeDescriptionSpec::chart(surface_key(hollow, high.wall)),
                    carrier: up.carrier.clone(),
                    param_start: up.span.0,
                    param_end: up.span.1,
                };
                hollow.set_edge_curve(riser, spec, site.tol).map_err(&rim)?;
                laid.push(up);
                // Above a step the walk is on the higher end's side.
                if step.low_before {
                    (after, after)
                } else {
                    (he, he)
                }
            }
            _ => (after, after),
        };
        let (first, stop) = if corner.strips {
            let from = point(hollow, start(hollow, first));
            let to = point(site.operand, corner.source);
            let up = hollow
                .mev(
                    MevSite::Fan {
                        he1: first,
                        he2: next,
                    },
                    to,
                    EdgeCurveSpec::line_between(from, to),
                    site.tol,
                )
                .map_err(&rim)?;
            let (Some(a), Some(b)) = (end_of((i + n - 1) % n), end_of(i)) else {
                unreachable!("a corner between two strips has both")
            };
            let (a, b) = (a.clone(), b.clone());
            if one_surface(site.operand, &ring.sides[(i + n - 1) % n], &ring.sides[i]) {
                laid.push(chord(hollow, up.edge));
            } else {
                laid.push(between(
                    hollow,
                    up.edge,
                    (&a.surface, &b.surface),
                    (ring.face, ring.sides[i].of),
                    site,
                )?);
            }
            made.struts.push((up.edge, corner.source));
            (up.he_minus, up.he_minus)
        } else {
            (first, first)
        };
        starts.push(first);
        stops.push(stop);
    }
    // The mouth's face, which the walk below leaves the ring's own.
    let mut mouth = hollow.face_of_linked(ring.sides[0].he);
    for (i, side) in ring.sides.iter().enumerate() {
        let Some(strip) = &side.strip else {
            continue;
        };
        let next = (i + 1) % n;
        let place = |corner: usize, leaves: bool| {
            let corner = &ring.corners[corner];
            let step = corner
                .step
                .as_ref()
                .filter(|step| step.low_before == leaves);
            step.and_then(|step| step.along)
                .unwrap_or_else(|| (side.near(leaves), false))
        };
        let ((ta, past_a), (tb, past_b)) = (place(i, false), place(next, true));
        let run = if side.ahead { tb - ta } else { ta - tb };
        let run = run * side.outer.curve().deriv(ta).norm();
        if site.sign(ShellRead::EndRunsOn, run)? != Sign::Positive {
            return Err(barred(ring.face, side.of, SquareEndBar::Short));
        }
        let along = |carrier: &StatedCurve<T>, (from, to): (T, T), ahead: bool| {
            if ahead {
                (carrier.clone(), (from, to))
            } else {
                (carrier.reversed(), (-from, -to))
            }
        };
        let (he1, he2) = (starts[i], stops[next]);
        // One edge all the way round: the new face is the mouth's, and its
        // edge runs back along the strip.
        let round = he1 == he2;
        let (carrier, span) = if round {
            along(&side.outer, (tb, ta), !side.ahead)
        } else {
            along(&side.outer, (ta, tb), side.ahead)
        };
        let spec = scaffold(&carrier, span);
        let pending = pending(hollow, mouth);
        let top = hollow
            .mef(MefSite::Chords { he1, he2 }, spec, pending, site.tol)
            .map_err(&rim)?;
        let face = if round {
            core::mem::replace(&mut mouth, top.face)
        } else {
            // The mouth's walk now leaves this corner along the new edge.
            stops[i] = top.he_plus;
            top.face
        };
        worn.push(Worn {
            face,
            end: strip.end.clone(),
            chart: ring.sides[charts[i]].edge,
        });
        made.ends.push(EndFace {
            face,
            wall: side.of,
            edge: side.edge,
        });
        if round && matches!(strip.end.surface, Surface::Plane { .. }) {
            ring_of(hollow, ring.face, side, strip, (made, laid), site)?;
        }
        // A strip that runs on past its own edge leaves the opened face's
        // outline at the corner.
        let mut shared = Laid {
            edge: top.edge,
            carrier,
            span,
        };
        for (past, corner, at_end) in [(past_b, next, true), (past_a, i, false)] {
            if !past {
                continue;
            }
            let corner = &ring.corners[corner];
            let near = side.near(at_end);
            let t = if side.ahead { near } else { -near };
            let to = point(site.operand, corner.source);
            // The transient edge has parameters of its own along a line.
            let transient = hollow.stored_curve(shared.edge).map_err(&rim)?;
            let on_edge = transient.carrier().param_near(to, t).unwrap_or(t);
            let cut = hollow
                .split_edge_at(shared.edge, on_edge, to, site.tol)
                .map_err(&rim)?;
            // The piece that keeps its key is the one before the cut.
            let (from, until) = shared.span;
            let past = if at_end {
                shared.span = (from, t);
                Laid {
                    edge: cut.new_edge,
                    carrier: shared.carrier.clone(),
                    span: (t, until),
                }
            } else {
                let past = Laid {
                    edge: shared.edge,
                    carrier: shared.carrier.clone(),
                    span: (from, t),
                };
                shared.edge = cut.new_edge;
                shared.span = (t, until);
                past
            };
            made.past.push((past.edge, side.edge, corner.source));
            laid.push(past);
        }
        let stop = |corner: usize, leaves: bool| {
            let at = &ring.corners[corner];
            let step = at.step.as_ref().filter(|step| step.low_before == leaves);
            match step.and_then(|step| step.along) {
                Some((t, false)) => StretchEnd::Along(t),
                _ => StretchEnd::Corner(at.source),
            }
        };
        let (from, to) = (stop(i, false), stop(next, true));
        let data = proven(&hollow.edges, shared.edge, EntityId::Edge);
        let ends = [data.he_plus, data.he_minus].map(|he| start(hollow, he));
        let ends = if round { [ends[1], ends[0]] } else { ends };
        let ends = [(ends[0], from), (ends[1], to)].map(|(vertex, at)| StretchStop { vertex, at });
        made.shared.push(Stretch {
            mouth: shared.edge,
            edge: side.edge,
            ends: if side.ahead { ends } else { [ends[1], ends[0]] },
            between_open: false,
        });
        laid.push(shared);
    }
    Ok(mouth)
}

/// The flat ring that a strip is where its edge goes all the way round, without
/// the edge across it that it was cut along: a plane needs none. The lesser of
/// its two circles is its hole.
fn ring_of<T: Decide>(
    hollow: &mut Body<T>,
    opened: FaceKey,
    side: &Side<T>,
    strip: &Strip<T>,
    (made, laid): (&mut Mouths<T>, &mut Vec<Laid<T>>),
    site: &Site<'_, T>,
) -> Result<(), ShellError<T>> {
    let Some((across, _)) = made.struts.pop() else {
        unreachable!("a strip that goes all the way round was cut along an edge across it")
    };
    laid.retain(|laid| laid.edge != across);
    let radius = |curve: &Curve3<T>| curve.as_circle().map(geom::Circle::radius);
    let (Some(foot), Some(edge)) = (radius(&strip.foot), radius(side.outer.curve())) else {
        unreachable!("an edge that goes all the way round with its surface is a circle")
    };
    let closes_in = site.sign(ShellRead::FootRound, edge - foot)? == Sign::Positive;
    let data = proven(&hollow.edges, across, EntityId::Edge);
    let (mut hole, mut rest) = (data.he_plus, data.he_minus);
    let mut at = next_of(hollow, hole);
    let mut foot_after = false;
    while at != rest {
        foot_after |= edge_of(hollow, at) == side.edge;
        at = next_of(hollow, at);
    }
    if foot_after != closes_in {
        core::mem::swap(&mut hole, &mut rest);
    }
    hollow.kemr(hole, rest).map(drop).map_err(rim(opened))
}

/// Whether two neighbouring strips are on one surface: their walls are on
/// one, as are the edges' opened faces, so the two edges are pieces of one
/// curve.
fn one_surface<T: Real>(operand: &Body<T>, a: &Side<T>, b: &Side<T>) -> bool {
    surface_key(operand, a.of) == surface_key(operand, b.of)
}

/// A transient spec along `carrier`, a line or a circle.
fn scaffold<T: Decide>(carrier: &StatedCurve<T>, span: (T, T)) -> EdgeCurveSpec<T> {
    EdgeCurveSpec::arc_of_circle(carrier.clone(), span.0, span.1).unwrap_or_else(|| {
        let curve = carrier.curve();
        EdgeCurveSpec::line_between(curve.eval(span.0), curve.eval(span.1))
    })
}

/// `edge` straight from its one vertex to its other.
fn chord<T: Decide>(body: &Body<T>, edge: EdgeKey) -> Laid<T> {
    let data = proven(&body.edges, edge, EntityId::Edge);
    let [a, b] = [data.he_plus, data.he_minus].map(|he| point(body, start(body, he)));
    let spec = EdgeCurveSpec::line_between(a, b);
    Laid {
        edge,
        span: (spec.param_start, spec.param_end),
        carrier: spec.carrier,
    }
}

/// **The curve that `edge` runs on between two surfaces**: straight between
/// two planes, and where both hold its chord, and otherwise an arc of their
/// section.
fn between<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    (a, b): (&Surface<T>, &Surface<T>),
    (face, wall): (FaceKey, FaceKey),
    site: &Site<'_, T>,
) -> Result<Laid<T>, ShellError<T>> {
    let straight = chord(body, edge);
    let (line, span) = (straight.carrier.curve(), straight.span);
    // A chord of these surfaces stands farthest off them about its middle. One
    // that the band cannot tell from their section takes the section, and so
    // does one across a round wall, however short: no straight edge of such a
    // wall but its ruling is measured.
    let (from, to) = (line.eval(span.0), line.eval(span.1));
    let middle = line.eval(mid_param(span.0, span.1));
    let zero = |off: T| {
        let why = "the section is the curve, whether or not its chord is on both";
        let read = one_sided(ShellRead::ChordOnEnd, Margin::of(off), site.band, why);
        read.answers(SizedPass::Zero).is_some()
    };
    let held = [a, b].iter().all(|surface| {
        let on = || zero(geom_brep::implicit_residual(surface, middle));
        // How far the chord leaves the ruling that runs along `ruling`.
        let off_ruling = |ruling: Vec3<T>| {
            let along = ruling.normalize();
            let run = to - from;
            (run - along * run.dot(along)).norm()
        };
        match surface {
            Surface::Plane { .. } => true,
            Surface::Cylinder { frame, .. } => on() && zero(off_ruling(frame.axis())),
            // A cone's origin is its apex.
            Surface::Cone(cone) => on() && zero(off_ruling(middle - cone.apex())),
            _ => on(),
        }
    });
    if held {
        return Ok(straight);
    }
    let curved = || barred(face, wall, SquareEndBar::Curved);
    if let Some((carrier, span)) = open_conic([a, b], ends_of(body, edge), site) {
        return Ok(Laid {
            edge,
            carrier,
            span,
        });
    }
    let region = geom_brep::Reach::of_span(line, span).map_err(|_| curved())?;
    let arc = crate::offset_derive::section_near(
        None::<geom_core::NoLane>,
        (a, b),
        (line, span),
        &region,
        geom_brep::edge_extent_inf(line, span.0, span.1),
        site.band,
    )
    .map_err(|source| ShellError::Escalated { source })?
    .map_err(|_| curved())?;
    let start = arc.param_near(from, T::zero()).ok_or_else(curved)?;
    let end = arc.param_near(to, start).ok_or_else(curved)?;
    Ok(Laid {
        edge,
        carrier: StatedCurve::new(arc),
        span: (start, end),
    })
}

/// **Every face of the mouths on its surface**, each edge described by the two
/// faces it is between.
fn finish<T: Decide + crate::props::AtRestPolicy>(
    hollow: &mut Body<T>,
    opened: &[FaceKey],
    made: &Mouths<T>,
    (worn, laid): (Vec<Worn<T>>, Vec<Laid<T>>),
    site: &Site<'_, T>,
) -> Result<(), ShellError<T>> {
    // The charts the faces take: one for the mouths of one surface, and one
    // for the strips beside walls of one surface at one opened face's edge.
    struct Chart<T: Real> {
        surface: Surface<T>,
        faces: Vec<(FaceKey, FaceSense)>,
    }
    let operand = site.operand;
    let mut charts: Vec<Chart<T>> = Vec::new();
    let mut by_surface: BTreeMap<crate::geometry::SurfaceKey, usize> = BTreeMap::new();
    for &face in opened {
        let view = operand.proven_face(face);
        let at = *by_surface
            .entry(view.record().surface)
            .or_insert(charts.len());
        if at == charts.len() {
            charts.push(Chart {
                surface: view.expect_described().clone(),
                faces: Vec::new(),
            });
        }
        let mouth = made.faces.get(&face).copied().unwrap_or(face);
        charts[at].faces.push((mouth, view.record().sense));
    }
    let mut by_edge: BTreeMap<EdgeKey, usize> = BTreeMap::new();
    for Worn { face, end, chart } in worn {
        // The hollow is on the side that the wall's end looks to.
        let sense = end.sense.reversed();
        let at = *by_edge.entry(chart).or_insert(charts.len());
        if at == charts.len() {
            charts.push(Chart {
                surface: end.surface,
                faces: Vec::new(),
            });
        }
        charts[at].faces.push((face, sense));
    }
    let chart_of = |face: FaceKey| {
        charts
            .iter()
            .position(|chart| chart.faces.iter().any(|&(f, _)| f == face))
    };
    let mut specs: Vec<(EdgeKey, Redescription<T>)> = Vec::new();
    let mut done: BTreeSet<EdgeKey> = BTreeSet::new();
    let of_mouths: Vec<FaceKey> = charts
        .iter()
        .flat_map(|chart| chart.faces.iter().map(|&(face, _)| face))
        .collect();
    for &face in &of_mouths {
        for he in hollow.proven_face(face).half_edges() {
            let edge = edge_of(hollow, he);
            if !done.insert(edge) {
                continue;
            }
            let sides = [face, hollow.face_of_linked(mate_of(hollow, he))];
            let keys = sides.map(|f| surface_key(hollow, f));
            let laid = laid.iter().find(|laid| laid.edge == edge);
            let mut spec = match laid {
                Some(laid) => EdgeCurveSpec {
                    description: EdgeDescriptionSpec::chart(keys[0]),
                    carrier: laid.carrier.clone(),
                    param_start: laid.span.0,
                    param_end: laid.span.1,
                },
                None => hollow
                    .stored_curve(edge)
                    .map_err(rim(opened[0]))?
                    .restated_spec(),
            };
            let worn = sides.map(chart_of);
            spec.description = if sides[0] == sides[1] {
                EdgeDescriptionSpec::wrap(keys[0])
            } else if worn[0].is_some() && worn[0] == worn[1] {
                EdgeDescriptionSpec::chart(keys[0])
            } else {
                let surfaces = [0, 1].map(|i| match worn[i] {
                    Some(at) => &charts[at].surface,
                    None => hollow.proven_face(sides[i]).expect_described(),
                });
                super::outline::of_pair(
                    hollow,
                    (edge, sides),
                    [(keys[0], surfaces[0]), (keys[1], surfaces[1])],
                    (spec.carrier.curve(), (spec.param_start, spec.param_end)),
                    site.band,
                )?
            };
            specs.push((
                edge,
                if laid.is_some() {
                    Redescription::TakesCurve(spec)
                } else {
                    Redescription::KeepsCurve(spec.description)
                },
            ));
        }
    }
    let charts = charts
        .into_iter()
        .map(|chart| {
            let (face, sense) = chart.faces[0];
            let first = Rechart::new(chart.surface, face, sense);
            chart.faces[1..]
                .iter()
                .fold(first, |rechart, &(face, sense)| rechart.with(face, sense))
        })
        .collect();
    hollow
        .set_face_surfaces_describing(charts, &specs, site.tol)
        .map(drop)
        .map_err(rim(opened[0]))
}
