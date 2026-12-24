//! **The ends of an opened shell's walls.**
//!
//! An opened face is no wall, so the walls beside it end, each square
//! along the edge it had with the opened face ([`crate::square_end`]).
//! Here the closed cavity's side of that face is cut to those ends:
//!
//! 1. the opened faces, and their twins on the cavity, each become one
//!    face with nothing but the rim for its boundary ([`bare`]);
//! 2. the cavity's rim moves to where each wall's end meets its inner
//!    side ([`cut`]): each rim edge carried along its own wall's normal by
//!    the thickness;
//! 3. the two sides are glued and the band between them is cut into one
//!    face for each end ([`band`]).
//!
//! No surface of an opened face is read: from step 1 on it is pending, and
//! the rim's edges are described on the walls alone until the ends are
//! minted.
//!
//! **Where two walls meet at the rim**, each end meets the cavity's edge
//! between them at a place of its own. Where the two places are one, the
//! ends share a straight edge, or are one face where they lie on one
//! surface. Where they are two, the ends stand at different heights, and
//! the step between them is a face of its own, in the plane of the walls'
//! edge and the cavity's.
//!
//! No plane holds both those edges where the cavity's is curved. There one
//! of the two walls is flat, and **the flat wall keeps the corner**
//! ([`Hold`]): its end runs on along the round wall's edge as far as the
//! plane of its own inner side, and the round wall's end stops at that
//! plane. The step is then in that plane, or, where the flat wall is the
//! one nearer the opening, is part of its inner side.

use geom::{Curve3, Surface, SurfaceKind};
use geom_brep::{
    EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, MappedCurve, implicit_outward_normal,
};
use geom_core::{Point3, Size, Vec3};

use super::*;
use crate::attach::Rechart;
use crate::euler::{FaceSurface, MefSite};
use crate::euler_ring::MekrSite;
use crate::geometry::SurfaceKey;
use crate::square_end::{EndEdge, NoSquareEnd, SquareEnd, square_end};

/// A wall that ends at the rim, on the operand's edge `edge`.
struct Rim<T: Real> {
    edge: EdgeKey,
    twin: EdgeKey,
    /// The surface the wall's inner side is on.
    inner: SurfaceKey,
    end: SquareEnd<T>,
    /// `edge`'s curve carried in along the wall's normal, at its
    /// parameters.
    carried: Curve3<T>,
    /// `edge`'s own interval, as `he_plus` runs.
    span: (T, T),
    /// The authority `edge` was described by, kept across the move.
    declared: Option<MappedCurve<T>>,
    /// The body's edges that lie on `edge`: itself, until a [`Hold`] cuts it.
    pieces: Vec<EdgeKey>,
}

/// Where the walls beside one corner of the rim end.
enum Corner<T: Real> {
    /// Both ends reach the cavity at one place, on the cavity's edge
    /// `along` where the walls are two. `parts` where the ends are two
    /// faces.
    One {
        at: Point3<T>,
        along: Option<EdgeKey>,
        parts: bool,
    },
    /// The end before the corner stands at `before` and the one after it at
    /// `after`, both on the cavity's edge `along`.
    Step {
        before: Point3<T>,
        after: Point3<T>,
        along: EdgeKey,
        /// Whether the one before is the one nearer the opening.
        before_is_high: bool,
        /// How the walls part where the edge `along` is curved.
        hold: Option<Hold<T>>,
    },
}

/// **A corner that a flat wall keeps**: its end runs on along the round
/// wall's edge as far as the plane of its own inner side, and the round
/// wall's end stops at that plane.
#[derive(Clone, Copy)]
struct Hold<T> {
    /// Whether the round wall is the one before the corner.
    round_is_before: bool,
    /// Where its edge crosses the plane, in the edge's parameter.
    at: T,
}

/// What an edge with no square end refuses with.
const NO_KIND: &str = "a wall beside it ends along an edge that is neither straight nor a circle \
                       its surface turns with";

/// What a flat wall that cannot keep its corner refuses with.
const NO_HOLD: &str = "a flat wall and a round one beside it end at different heights, and the \
                       flat one's end does not follow the round one's edge as far as its own \
                       inner side";

/// The refusal of a rim this cannot build.
fn cannot<T: Real>(face: FaceKey, what: &'static str) -> ShellError<T> {
    ShellError::OpenFaceRimNotExpressible { face, what }
}

/// What the walls around one opening end by.
pub(super) struct Site<'a, T: Real> {
    /// The face a refusal names.
    pub(super) named: FaceKey,
    pub(super) thickness: T,
    /// Each cavity edge and vertex by the operand's it is the twin of.
    pub(super) edges: &'a SecondaryMap<EdgeKey, EdgeKey>,
    pub(super) vertices: &'a SecondaryMap<VertexKey, VertexKey>,
    pub(super) band: Band,
    pub(super) tol: Tol,
}

impl<T: Decide + crate::props::AtRestPolicy> Site<'_, T> {
    fn rim_error(&self) -> impl Fn(EulerOpError) -> ShellError<T> + use<T> {
        let face = self.named;
        move |error| ShellError::Rim {
            face,
            error: error.from_driver(),
        }
    }
}

fn start<T: Real>(body: &Body<T>, he: HeKey) -> VertexKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).start
}

fn edge_of<T: Real>(body: &Body<T>, he: HeKey) -> EdgeKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).edge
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
    let data = proven(&body.faces, face, EntityId::Face);
    core::iter::once(data.outer)
        .chain(data.rings.iter().copied())
        .collect()
}

/// Whether `edge` runs on a spline.
fn on_a_spline<T: Decide + crate::props::AtRestPolicy>(body: &Body<T>, edge: EdgeKey) -> bool {
    let data = body.proven_edge(edge);
    data.certified()
        .is_some_and(|curve| matches!(curve.carrier(), Curve3::Nurbs(_)))
}

/// `edge` described on the surface of `face`, one of its two; a spline is
/// a chord meanwhile, since no edge that comes here keeps one: it dies with
/// the opened faces, or takes its wall's own curve.
fn on_chart<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    tol: Tol,
) -> Result<(), EulerOpError> {
    let data = proven(&body.edges, edge, EntityId::Edge);
    let [a, b] = [data.he_plus, data.he_minus].map(|he| start(body, he));
    if on_a_spline(body, edge) && a != b {
        let chord = EdgeCurveSpec::line_between(point(body, a), point(body, b));
        return body.set_edge_curve(edge, chord, tol).map(drop);
    }
    let surface = proven(&body.faces, face, EntityId::Face).surface;
    let stored = body
        .proven_edge(edge)
        .certified()
        .unwrap_or_else(|| unreachable!("{edge:?} bounds a face of a finished wall"));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart(surface),
        ..stored.restated_spec()
    };
    body.set_edge_curve(edge, spec, tol).map(drop)
}

/// **The faces of `region` made one face**, bounded by the edges it has
/// with other faces and nothing else, on a pending surface.
pub(super) fn bare<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    region: &[FaceKey],
    named: FaceKey,
    tol: Tol,
    dead: &mut ShellRetired,
) -> Result<FaceKey, ShellError<T>> {
    let rim = |error: EulerOpError| ShellError::Rim {
        face: named,
        error: error.from_driver(),
    };
    let kept = region[0];
    // Every edge of the region goes onto the surface of a face that
    // outlives it: a rim edge onto its wall's.
    let mut alive = region.to_vec();
    let sides = |body: &Body<T>, edge| {
        let data = proven(&body.edges, edge, EntityId::Edge);
        crate::readback::edge_sides_of(body, edge, data).faces()
    };
    for &face in region {
        for he in body.proven_face(face).half_edges() {
            let wall = body.face_of_linked(mate_of(body, he));
            if !region.contains(&wall) {
                on_chart(body, edge_of(body, he), wall, tol).map_err(rim)?;
            }
        }
    }
    while alive.len() > 1 {
        let shared = alive.iter().find_map(|&face| {
            if face == kept || !proven(&body.faces, face, EntityId::Face).rings.is_empty() {
                return None;
            }
            body.proven_face(face).half_edges().into_iter().find(|&he| {
                let other = body.face_of_linked(mate_of(body, he));
                other != face && alive.contains(&other)
            })
        });
        let Some(he) = shared else {
            return Err(cannot(
                named,
                "the faces opened there do not join into one through the edges they share",
            ));
        };
        let dying = body.face_of_linked(he);
        for he in body.proven_face(dying).half_edges() {
            let other = body.face_of_linked(mate_of(body, he));
            if other != dying && alive.contains(&other) {
                on_chart(body, edge_of(body, he), other, tol).map_err(rim)?;
            }
        }
        let killed = body.kef(he).map_err(rim)?;
        dead.faces.push(killed.killed_face);
        dead.edges.push(killed.killed_edge);
        dead.loops.push(killed.killed_loop);
        dead.surfaces.extend(killed.killed_surface);
        alive.retain(|&f| f != dying);
    }
    // An edge the one face has on both its sides is no part of the rim: a
    // spur dies with its tip, and a seam or a slit parts the loop in two.
    while let Some((_, he1, he2)) = duplicate_in_loop(body, kept, &[]) {
        let is_tip = |body: &Body<T>, he: HeKey| {
            !crate::surface_boundary::tips(body, &[he])
                .unwrap_or_else(|| unreachable!("{he:?} was walked as a member of a live loop"))
                .is_empty()
        };
        if let Some(he) = [he1, he2].into_iter().find(|&he| is_tip(body, he)) {
            let killed = body.kev(he).map_err(rim)?;
            dead.edges.push(killed.killed_edge);
            dead.vertices.push(killed.killed_vertex);
        } else {
            let made = body.kemr(he1, he2).map_err(rim)?;
            dead.edges.push(made.killed_edge);
        }
    }
    debug_assert!(
        body.proven_face(kept).half_edges().iter().all(|&he| {
            let (a, b) = sides(body, edge_of(body, he));
            a != b
        }),
        "the region's own edges are gone"
    );
    let sense = proven(&body.faces, kept, EntityId::Face).sense;
    body.set_face_surface(kept, FaceSurface::Pending { sense })
        .map_err(rim)?;
    Ok(kept)
}

/// `edge`'s curve carried by `thickness` against the normal `normal` at its
/// parameter `at`, which keeps its parameters: a line moves along, and a
/// circle, whose normal keeps one angle to its axis, moves along the axis
/// and closes in on it. `None` for any other curve.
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
    Some(Curve3::Circle(
        circle
            .translated(-(axis * (normal.dot(axis) * thickness)))
            .concentric(radius),
    ))
}

/// **The walls that end at the rim of `opened`**, loop by loop, each loop's
/// in the order it walks them, read before anything moves.
fn rims<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    opened: FaceKey,
    site: &Site<'_, T>,
) -> Result<Vec<Vec<Rim<T>>>, ShellError<T>> {
    let read = |he: HeKey| {
        let edge = edge_of(body, he);
        let mate = mate_of(body, he);
        let wall = body.face_of_linked(mate);
        let view = body.proven_face(wall);
        let (surface, sense) = (view.expect_described(), view.record().sense);
        let data = body.proven_edge(edge);
        let curve = data
            .certified()
            .unwrap_or_else(|| unreachable!("{edge:?} bounds a wall of a finished body"));
        let span = curve.params();
        let at = geom_core::mid_param(span.0, span.1);
        let end = square_end(
            (surface, sense),
            &EndEdge {
                carrier: curve.carrier(),
                at,
                along: data.record().he_plus == mate,
            },
            site.thickness,
            site.band,
        )
        .map_err(|why| match why {
            NoSquareEnd::NoKind => cannot(site.named, NO_KIND),
            NoSquareEnd::Undecided(source) => ShellError::Escalated { source },
        })?;
        let normal = implicit_outward_normal(surface, sense, curve.carrier().eval(at)).vec();
        let carried = carried(curve.carrier(), at, normal, site.thickness)
            .unwrap_or_else(|| unreachable!("an edge with a square end is a line or a circle"));
        let twin = site.edges[edge];
        let inner_wall = [proven(&body.edges, twin, EntityId::Edge)]
            .into_iter()
            .flat_map(|d| [d.he_plus, d.he_minus])
            .map(|he| body.face_of_linked(he))
            .map(|f| proven(&body.faces, f, EntityId::Face).surface)
            .find(|&k| body.surfaces.get(k).is_some_and(|s| s.described().is_ok()))
            .unwrap_or_else(|| unreachable!("{twin:?} bounds the inner side of a wall"));
        Ok(Rim {
            edge,
            twin,
            inner: inner_wall,
            end,
            carried,
            span,
            declared: match curve.restated_description() {
                EdgeDescriptionSpec::OnPair { declared, .. }
                | EdgeDescriptionSpec::Chart { declared, .. } => declared,
                _ => None,
            },
            pieces: vec![edge],
        })
    };
    loops_of(body, opened)
        .into_iter()
        .map(|r#loop| cycle_of(body, r#loop).into_iter().map(read).collect())
        .collect()
}

/// The surface the inner side of `rim`'s wall is on.
fn inner_of<'b, T: Real>(body: &'b Body<T>, rim: &Rim<T>) -> &'b Surface<T> {
    body.surfaces
        .get(rim.inner)
        .and_then(|slot| slot.described().ok())
        .unwrap_or_else(|| unreachable!("{:?} is under an inner wall", rim.inner))
}

/// The place of one corner of the rim, read from the walls either side of
/// it: `before`'s end stops there and `after`'s starts.
#[allow(clippy::too_many_arguments)]
fn corner<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (arriving, leaving): (HeKey, HeKey),
    (before, after): (&Rim<T>, &Rim<T>),
    site: &Site<'_, T>,
) -> Result<Corner<T>, ShellError<T>> {
    let parts = !one_surface(before, after, site)?;
    // The walls' edges that end at this corner, walked from the later
    // wall round to the earlier one.
    let mut kept = Vec::new();
    let mut at = next_of(body, mate_of(body, leaving));
    let last = mate_of(body, arriving);
    while at != last {
        kept.push(at);
        at = next_of(body, mate_of(body, at));
    }
    let arrives = proven(&body.edges, edge_of(body, arriving), EntityId::Edge).he_plus == arriving;
    let reached = before.carried.eval(if arrives {
        before.span.1
    } else {
        before.span.0
    });
    let [edge] = kept[..] else {
        if kept.is_empty() {
            return Ok(Corner::One {
                at: reached,
                along: None,
                parts,
            });
        }
        return Err(cannot(
            site.named,
            "three walls or more meet at a corner of its boundary",
        ));
    };
    let along = site.edges[edge_of(body, edge)];
    let curve = body
        .proven_edge(along)
        .certified()
        .unwrap_or_else(|| unreachable!("{along:?} bounds two inner walls"));
    let (carrier, span) = (curve.carrier(), curve.params());
    let twin = site.vertices[start(body, leaving)];
    let first = proven(&body.edges, along, EntityId::Edge).he_plus;
    let here = if start(body, first) == twin {
        span.0
    } else {
        span.1
    };
    let near = carrier.param_near(reached, here).unwrap_or(here);
    let crossing = |surface: &Surface<T>, carrier: &Curve3<T>, near: T, span: (T, T)| {
        crate::offset_derive::analytic_root(surface, carrier, near, (carrier, span), site.band)
            .map_err(|source| ShellError::Escalated { source })?
            .map(|t| carrier.eval(t))
            .map_err(|_| {
                cannot(
                    site.named,
                    "the end of a wall beside it does not cross the edge that wall has with the \
                     next one",
                )
            })
    };
    // An end meets the cavity's edge where its own wall's carried rim meets
    // the other wall, which is how it is read where that edge is a spline,
    // whose carrier stops at its ends.
    let place = |own: &Rim<T>, other: &Rim<T>, near_here: T| {
        if matches!(carrier, Curve3::Nurbs(_)) {
            crossing(inner_of(body, other), &own.carried, near_here, own.span)
        } else {
            crossing(&own.end.surface, carrier, near, span)
        }
    };
    let leaves = proven(&body.edges, edge_of(body, leaving), EntityId::Edge).he_plus == leaving;
    let p = place(
        before,
        after,
        if arrives {
            before.span.1
        } else {
            before.span.0
        },
    )?;
    let q = place(
        after,
        before,
        if leaves { after.span.0 } else { after.span.1 },
    )?;
    if decide(ShellRead::EndsMeet, Margin::of((q - p).norm()), site.band).map_err(|source| {
        ShellError::Escalated {
            source: source.erased(),
        }
    })? == Sign::Zero
    {
        return Ok(Corner::One {
            at: p,
            along: Some(along),
            parts,
        });
    }
    let hold = if carrier.as_line().is_some() {
        None
    } else {
        Some(hold(body, start(body, leaving), (before, after), site)?)
    };
    // Into the walls, away from the opening.
    let runs = carrier.deriv(near).normalize();
    let inward = if start(body, first) == twin {
        runs
    } else {
        -runs
    };
    let deeper = decide(
        ShellRead::DeeperEnd,
        Margin::of((q - p).dot(inward)),
        site.band,
    )
    .map_err(|source| ShellError::Escalated {
        source: source.erased(),
    })?;
    Ok(Corner::Step {
        before: p,
        after: q,
        along,
        before_is_high: deeper == Sign::Positive,
        hold,
    })
}

/// **Which of two walls keeps the corner `at`** where the cavity's edge
/// between them is curved: the flat one, whose end has to be in the plane
/// of the round one's edge.
fn hold<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    at: VertexKey,
    (before, after): (&Rim<T>, &Rim<T>),
    site: &Site<'_, T>,
) -> Result<Hold<T>, ShellError<T>> {
    let inner = |rim| inner_of(body, rim);
    let (flat, round) = if matches!(inner(before), Surface::Plane { .. }) {
        (before, after)
    } else if matches!(inner(after), Surface::Plane { .. }) {
        (after, before)
    } else {
        return Err(cannot(
            site.named,
            "two round walls beside it end at different heights on an edge between them that is \
             not straight",
        ));
    };
    let edge = body.proven_edge(round.edge);
    let curve = edge
        .certified()
        .unwrap_or_else(|| unreachable!("{:?} bounds a finished wall", round.edge));
    let (carrier, span) = (curve.carrier(), curve.params());
    let from = if start(body, edge.record().he_plus) == at {
        span.0
    } else {
        span.1
    };
    let crossing =
        crate::offset_derive::analytic_root(inner(flat), carrier, from, (carrier, span), site.band)
            .map_err(|source| ShellError::Escalated { source })?
            .map_err(|_| cannot(site.named, NO_HOLD))?;
    // A circle is in the plane that three of its points are in, and the
    // corner is one.
    let mouth = [crossing, geom_core::mid_param(from, crossing)]
        .map(|t| geom_brep::implicit_residual(&flat.end.surface, carrier.eval(t)));
    for off in mouth {
        let sign = decide(ShellRead::MouthOnEnd, Margin::of(off), site.band).map_err(|source| {
            ShellError::Escalated {
                source: source.erased(),
            }
        })?;
        if sign != Sign::Zero {
            return Err(cannot(site.named, NO_HOLD));
        }
    }
    Ok(Hold {
        round_is_before: core::ptr::eq(round, before),
        at: crossing,
    })
}

/// Whether two walls' ends at one corner lie on one surface.
fn one_surface<T: Decide>(
    a: &Rim<T>,
    b: &Rim<T>,
    site: &Site<'_, T>,
) -> Result<bool, ShellError<T>> {
    let desc = |end: &SquareEnd<T>| {
        crate::face_normal::carrier_desc_facing(end.sense, &end.surface)
            .unwrap_or_else(|| unreachable!("a square end is a plane, a cylinder or a cone"))
    };
    let reach: Vec<_> = [a, b]
        .into_iter()
        .flat_map(|r| {
            let own = r.span;
            let mid = geom_core::mid_param(own.0, own.1);
            [own.0, mid, own.1].map(|t| r.carried.eval(t))
        })
        .map(geom_brep::ExtentBall::point)
        .collect();
    let ball = geom_brep::ExtentBall::enclosing(&reach)
        .unwrap_or_else(|| unreachable!("two rim edges have points"));
    geom_brep::carrier_eq(
        &desc(&a.end),
        &desc(&b.end),
        &geom_brep::ConsumedExtent::new(ball),
        site.band,
    )
    .map(|relation| relation == geom_brep::CarrierRelation::SameOriented)
    .map_err(|error| match error {
        geom_brep::CarrierEqError::Escalated { diag, .. } => ShellError::Escalated { source: diag },
        _ => cannot(
            site.named,
            "whether two neighbouring walls beside it end on one surface could not be told",
        ),
    })
}

fn next_of<T: Real>(body: &Body<T>, he: HeKey) -> HeKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).next
}

/// Where a wall's rim edge and the cavity's corners go.
struct Component<T: Real> {
    /// The operand's rim half-edges, in the rim's order, and each one's
    /// wall.
    hes: Vec<HeKey>,
    rims: Vec<Rim<T>>,
    /// The corner each half-edge starts at, and the operand's vertex there.
    corners: Vec<Corner<T>>,
    sources: Vec<VertexKey>,
}

/// The rim of `opened`, each loop with its corners, read before anything
/// moves.
fn components<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    opened: FaceKey,
    site: &Site<'_, T>,
) -> Result<Vec<Component<T>>, ShellError<T>> {
    let rims = rims(body, opened, site)?;
    loops_of(body, opened)
        .into_iter()
        .zip(rims)
        .map(|(r#loop, rims)| {
            let hes = cycle_of(body, r#loop);
            let n = hes.len();
            let corners = (0..n)
                .map(|i| {
                    let j = (i + n - 1) % n;
                    corner(body, (hes[j], hes[i]), (&rims[j], &rims[i]), site)
                })
                .collect::<Result<_, _>>()?;
            let sources = hes.iter().map(|&he| start(body, he)).collect();
            Ok(Component {
                hes,
                rims,
                corners,
                sources,
            })
        })
        .collect()
}

/// The cavity's side of one component, once its rim has moved: for each
/// corner, the vertex the end before it stops at and the one the end after
/// it starts at.
type Places = Vec<(VertexKey, VertexKey)>;

/// **The cavity's rim moved to where the walls' ends meet it** (module
/// docs, step 2).
fn place<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    components: &mut [Component<T>],
    site: &Site<'_, T>,
    cut: &mut RimNaming,
) -> Result<Vec<Places>, ShellError<T>> {
    let rim = site.rim_error();
    let mut moves: Vec<(VertexKey, Point3<T>)> = Vec::new();
    // Each riser: its edge, the inner wall it is on, and the cavity's edge
    // it lengthens.
    let mut risers: Vec<(EdgeKey, SurfaceKey, EdgeKey)> = Vec::new();
    // Each cavity edge between two walls that ends at the rim.
    let mut walls: Vec<EdgeKey> = Vec::new();
    let mut placed = Vec::with_capacity(components.len());
    for component in components.iter_mut() {
        let n = component.hes.len();
        let mut places = Places::with_capacity(n);
        for i in 0..n {
            let source = start(body, component.hes[i]);
            let w = site.vertices[source];
            match component.corners[i] {
                Corner::One { at, along, .. } => {
                    moves.push((w, at));
                    walls.extend(along);
                    places.push((w, w));
                }
                Corner::Step {
                    before,
                    after,
                    along,
                    before_is_high,
                    hold: _,
                } => {
                    let high = if before_is_high { (i + n - 1) % n } else { i };
                    let twin = component.rims[high].twin;
                    let from_here =
                        start(body, proven(&body.edges, twin, EntityId::Edge).he_plus) == w;
                    let (t0, t1) = body
                        .proven_edge(twin)
                        .certified()
                        .unwrap_or_else(|| unreachable!("{twin:?} bounds an inner wall"))
                        .params();
                    let made = body
                        .split_edge(twin, geom_core::mid_param(t0, t1), site.tol)
                        .map_err(&rim)?;
                    let riser = if from_here {
                        component.rims[high].twin = made.new_edge;
                        twin
                    } else {
                        made.new_edge
                    };
                    cut.high_vertices.push((made.vertex, source));
                    cut.risers.push((riser, source));
                    risers.push((riser, component.rims[high].inner, along));
                    walls.push(along);
                    let (top, bottom) = if before_is_high {
                        (before, after)
                    } else {
                        (after, before)
                    };
                    moves.push((made.vertex, top));
                    moves.push((w, bottom));
                    places.push(if before_is_high {
                        (made.vertex, w)
                    } else {
                        (w, made.vertex)
                    });
                }
            }
        }
        placed.push(places);
    }
    for (v, at) in moves {
        body.move_vertices(&[v], at)
            .unwrap_or_else(|| unreachable!("{v:?} is a vertex of the cavity's rim"));
    }
    let ends = |body: &Body<T>, edge: EdgeKey| {
        let data = proven(&body.edges, edge, EntityId::Edge);
        [data.he_plus, data.he_minus].map(|he| point(body, start(body, he)))
    };
    for component in &*components {
        for r in &component.rims {
            let [a, b] = ends(body, r.twin);
            let at = |p, near| {
                r.carried
                    .param_near(p, near)
                    .unwrap_or_else(|| unreachable!("a carried rim edge is a line or a circle"))
            };
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart(r.inner),
                carrier: r.carried.clone(),
                param_start: at(a, r.span.0),
                param_end: at(b, r.span.1),
            };
            body.set_edge_curve(r.twin, spec, site.tol).map_err(&rim)?;
        }
    }
    for (edge, inner, along) in risers {
        let [a, b] = ends(body, edge);
        let straight = body
            .proven_edge(along)
            .certified()
            .is_some_and(|curve| curve.carrier().as_line().is_some());
        let mut spec = EdgeCurveSpec::line_between(a, b);
        // One that lengthens a curved edge is a chord until the step it
        // bounds has a surface.
        if straight {
            spec.description = EdgeDescriptionSpec::chart(inner);
        }
        body.set_edge_curve(edge, spec, site.tol).map_err(&rim)?;
    }
    for edge in walls {
        let mut spec = body
            .proven_edge(edge)
            .certified()
            .unwrap_or_else(|| unreachable!("{edge:?} bounds two inner walls"))
            .restated_spec();
        let [a, b] = ends(body, edge);
        let near = (spec.param_start, spec.param_end);
        if matches!(spec.carrier, Curve3::Nurbs(_)) && {
            let kinds = walls_of(body, edge).map(Surface::kind);
            kinds.contains(&SurfaceKind::Plane) && kinds.contains(&SurfaceKind::Cone)
        } {
            let chord = EdgeCurveSpec::<T>::line_between(a, b);
            (spec.carrier, spec.param_start, spec.param_end) = section_arc(
                walls_of(body, edge),
                (&chord.carrier, chord.param_end),
                (a, b),
                site,
            )?;
            let sides = walls_faces(body, edge);
            let keys = sides.map(|f| proven(&body.faces, f, EntityId::Face).surface);
            let [a, b] = walls_of(body, edge);
            spec.description = on_pair(
                body,
                (edge, sides),
                [(keys[0], a), (keys[1], b)],
                &spec,
                None,
                site,
            )?;
            body.set_edge_curve(edge, spec, site.tol).map_err(&rim)?;
            continue;
        }
        // A spline has no parameter to read a point at, and its end is kept
        // where the root was read: at the vertex.
        spec.param_start = spec.carrier.param_near(a, near.0).unwrap_or(near.0);
        spec.param_end = spec.carrier.param_near(b, near.1).unwrap_or(near.1);
        crate::offset_restate::repin(
            &mut spec.description,
            (&spec.carrier, spec.param_start, spec.param_end),
        );
        body.set_edge_curve(edge, spec, site.tol).map_err(&rim)?;
    }
    Ok(placed)
}

/// **The opened face and its twin joined, and the band between them cut
/// into the walls' ends** (module docs, step 3).
#[allow(clippy::too_many_lines)]
fn band<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (opened, inner): (FaceKey, FaceKey),
    components: &[Component<T>],
    placed: &[Places],
    site: &Site<'_, T>,
    cut: &mut RimNaming,
    dead: &mut ShellRetired,
) -> Result<(), ShellError<T>> {
    let rim = site.rim_error();
    let pending = || FaceSurface::Pending {
        sense: FaceSense::ALONG,
    };
    // One face to a loop, on either side.
    for face in [opened, inner] {
        for ring in loops_of(body, face).into_iter().skip(1) {
            body.mfkrh(ring, pending()).map_err(&rim)?;
        }
    }
    // Each face the rim comes to, and the surface it takes.
    let mut faces: Vec<(FaceKey, SquareEnd<T>)> = Vec::new();
    for (component, places) in components.iter().zip(placed) {
        let n = component.hes.len();
        let outer = body.face_of_linked(component.hes[0]);
        let twin = |body: &Body<T>, i: usize| {
            let data = proven(&body.edges, component.rims[i].twin, EntityId::Edge);
            [data.he_plus, data.he_minus]
                .into_iter()
                .find(|&he| {
                    let face = body.face_of_linked(he);
                    let surface = proven(&body.faces, face, EntityId::Face).surface;
                    surface != component.rims[i].inner
                })
                .unwrap_or_else(|| unreachable!("a rim edge has the opened side"))
        };
        let under = body.face_of_linked(twin(body, 0));
        let splits: Vec<usize> = (0..n)
            .filter(|&i| !matches!(component.corners[i], Corner::One { parts: false, .. }))
            .collect();
        let edges = |from: usize, to: usize| -> Vec<EdgeKey> {
            let count = if to > from { to - from } else { to + n - from };
            (0..count)
                .map(|k| component.rims[(from + k) % n].edge)
                .collect()
        };
        let whole = splits.is_empty().then(|| component.rims[0].end.clone());
        let flat = matches!(&whole, Some(end) if matches!(end.surface, Surface::Plane { .. }));
        // On a plane the ring is the loop the other holds.
        let (host, guest) = match &whole {
            Some(end) if flat && !encloses(body, component, end, site)? => (under, outer),
            _ => (outer, under),
        };
        let fused = body.kfmrh(host, guest).map_err(&rim)?;
        // Any other face of either side was made here.
        dead.faces
            .extend([opened, inner].into_iter().filter(|&f| f == guest));
        dead.surfaces.extend(fused.killed_surface);
        dead.shells.extend(fused.killed_shell);
        if flat {
            let end = component.rims[0].end.clone();
            cut.ends.push(RimEnd {
                face: host,
                edges: edges(0, 0),
                outside: false,
            });
            faces.push((host, end));
            continue;
        }
        // The half-edge that starts at `w` in the loop `on` is in.
        let from = |body: &Body<T>, on: HeKey, w: VertexKey| {
            let mut at = on;
            loop {
                if start(body, at) == w {
                    return at;
                }
                at = next_of(body, at);
                assert!(at != on, "{w:?} is on the loop the rim is cut from");
            }
        };
        let strut = |body: &Body<T>, a: HeKey, b: HeKey| {
            EdgeCurveSpec::line_between(point(body, start(body, a)), point(body, start(body, b)))
        };
        let anchor = splits.first().copied().unwrap_or(0);
        let (target, ring) = (
            component.hes[anchor],
            from(body, twin(body, 0), places[anchor].1),
        );
        let spec = strut(body, target, ring);
        let first = body
            .mekr(MekrSite::Cycles { target, ring }, spec, site.tol)
            .map_err(&rim)?;
        dead.loops.push(first.killed_ring);
        // The strut at corner `i`, and whether it bounds the end before the
        // corner and the end after it.
        let leaving = |edge: EdgeKey, i: usize, sides: [bool; 2]| {
            let mut beside: Vec<EdgeKey> = [(i + n - 1) % n, i]
                .into_iter()
                .zip(sides)
                .filter(|(_, bounds)| *bounds)
                .map(|(k, _)| component.rims[k].edge)
                .collect();
            beside.dedup();
            RimStrut {
                edge,
                corner: component.sources[i],
                beside,
            }
        };
        let (before, after) = places[anchor];
        let sides = if before == after {
            [true; 2]
        } else {
            [false, true]
        };
        cut.struts.push(leaving(first.edge, anchor, sides));
        if splits.is_empty() {
            cut.ends.push(RimEnd {
                face: host,
                edges: edges(0, 0),
                outside: false,
            });
            faces.push((host, component.rims[0].end.clone()));
            continue;
        }
        let chord = |body: &mut Body<T>, he1: HeKey, he2: HeKey| {
            let spec = strut(body, he1, he2);
            body.mef(MefSite::Chords { he1, he2 }, spec, pending(), site.tol)
                .map(|made| (made.face, made.edge))
                .map_err(&rim)
        };
        // Each step's face and corner.
        let mut steps: Vec<(FaceKey, usize)> = Vec::new();
        for pair in splits.windows(2) {
            let (i, j) = (pair[0], pair[1]);
            let (before, after) = places[j];
            let he = from(body, component.hes[j], before);
            let (face, edge) = chord(body, he, component.hes[j])?;
            let sides = [true, before == after];
            cut.struts.push(leaving(edge, j, sides));
            cut.ends.push(RimEnd {
                face,
                edges: edges(i, j),
                outside: false,
            });
            faces.push((face, component.rims[i].end.clone()));
            if before != after {
                let he = from(body, component.hes[j], after);
                let (face, edge) = chord(body, he, component.hes[j])?;
                cut.struts.push(leaving(edge, j, [false, true]));
                steps.push((face, j));
            }
        }
        if before != after {
            let he = from(body, first.he_plus, before);
            let (face, edge) = chord(body, first.he_plus, he)?;
            cut.struts.push(leaving(edge, anchor, [true, false]));
            steps.push((face, anchor));
        }
        let last = splits[splits.len() - 1];
        cut.ends.push(RimEnd {
            face: host,
            edges: edges(last, anchor),
            outside: false,
        });
        faces.push((host, component.rims[last].end.clone()));
        for (face, i) in steps {
            let Some(end) = stand(body, (component, i), face, site, cut)? else {
                continue;
            };
            cut.ends.push(RimEnd {
                face,
                edges: Vec::new(),
                outside: false,
            });
            faces.push((face, end));
        }
    }
    finish(body, components, faces, cut, site)
}

/// **What the step `face` at corner `i` is on**: its own three corners'
/// plane, or, where a flat wall keeps the corner ([`Hold`]), the plane of
/// that wall's inner side. `None` where the flat wall is also the one that
/// ends nearer the opening: the step is then part of its inner side, and
/// is merged into it.
fn stand<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (component, i): (&Component<T>, usize),
    face: FaceKey,
    site: &Site<'_, T>,
    cut: &mut RimNaming,
) -> Result<Option<SquareEnd<T>>, ShellError<T>> {
    let rim = site.rim_error();
    let own = step(body, face);
    let Corner::Step {
        before_is_high,
        hold: Some(hold),
        ..
    } = component.corners[i]
    else {
        return Ok(Some(own));
    };
    let n = component.hes.len();
    let flat = &component.rims[if hold.round_is_before {
        i
    } else {
        (i + n - 1) % n
    }];
    if hold.round_is_before == before_is_high {
        let surface = inner_of(body, flat).clone();
        let (Surface::Plane { frame: faces }, Surface::Plane { frame: chart }) =
            (&own.surface, &surface)
        else {
            unreachable!("a corner is kept by a flat wall")
        };
        let along = own.sense.signed(faces.axis()).dot(chart.axis()) * site.thickness;
        let sign = decide(ShellRead::StepSide, Margin::of(along), site.band).map_err(|source| {
            ShellError::Escalated {
                source: source.erased(),
            }
        })?;
        return Ok(Some(SquareEnd {
            sense: FaceSense::of_same_sense(sign == Sign::Positive),
            surface,
        }));
    }
    let source = component.sources[i];
    let taken = |rows: &mut Vec<(EdgeKey, VertexKey)>| {
        let at = rows.iter().rposition(|&(_, v)| v == source);
        rows.remove(at.unwrap_or_else(|| unreachable!("{source:?} has a riser")))
            .0
    };
    let riser = taken(&mut cut.risers);
    let high = cut
        .high_vertices
        .iter()
        .rposition(|&(_, v)| v == source)
        .map(|at| cut.high_vertices.remove(at).0)
        .unwrap_or_else(|| unreachable!("{source:?} has a second place on the cavity"));
    let hes = body.proven_face(face).half_edges();
    let on_riser = hes
        .into_iter()
        .find(|&he| edge_of(body, he) == riser)
        .unwrap_or_else(|| unreachable!("{face:?} stands on {riser:?}"));
    body.kef(on_riser).map_err(&rim)?;
    // The flat wall's end starts at the corner itself, so the chord from
    // there to its old start goes with the start.
    let keeps = start(body, component.hes[i]);
    let (at, spare) = cut
        .struts
        .iter()
        .enumerate()
        .find_map(|(at, strut)| {
            let data = proven(&body.edges, strut.edge, EntityId::Edge);
            [data.he_plus, data.he_minus]
                .into_iter()
                .find(|&he| start(body, he) == keeps && start(body, mate_of(body, he)) == high)
                .map(|he| (at, he))
        })
        .unwrap_or_else(|| unreachable!("a chord joins {keeps:?} to {high:?}"));
    cut.struts.remove(at);
    let twin = proven(&body.edges, flat.twin, EntityId::Edge);
    let [a, b] = [twin.he_plus, twin.he_minus].map(|he| {
        let v = start(body, he);
        point(body, if v == high { keeps } else { v })
    });
    let at = |p, near| {
        flat.carried
            .param_near(p, near)
            .unwrap_or_else(|| unreachable!("a carried rim edge is a line or a circle"))
    };
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart(flat.inner),
        carrier: flat.carried.clone(),
        param_start: at(a, flat.span.0),
        param_end: at(b, flat.span.1),
    };
    body.kev_describing(spare, &[(flat.twin, spec)], site.tol)
        .map_err(&rim)?;
    Ok(None)
}

/// **The round walls' edges cut where a flat wall keeps a corner**
/// ([`Hold`]): the piece at the corner bounds the flat wall's end, and the
/// rim's corner is where the edge is cut.
fn cut_mouths<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    components: &mut [Component<T>],
    site: &Site<'_, T>,
    cut: &mut RimNaming,
) -> Result<(), ShellError<T>> {
    for component in components {
        let n = component.hes.len();
        for i in 0..n {
            let Corner::Step {
                hold: Some(hold), ..
            } = component.corners[i]
            else {
                continue;
            };
            let round = if hold.round_is_before {
                (i + n - 1) % n
            } else {
                i
            };
            let he = component.hes[round];
            let edge = edge_of(body, he);
            let data = body.proven_edge(edge);
            let curve = data
                .certified()
                .unwrap_or_else(|| unreachable!("{edge:?} bounds a finished wall"));
            let forward = data.record().he_plus == he;
            let (t0, t1) = curve.params();
            let speed = curve.carrier().deriv(hold.at).norm();
            for room in [hold.at - t0, t1 - hold.at] {
                let sign = decide(ShellRead::MouthRoom, Margin::of(room * speed), site.band)
                    .map_err(|source| ShellError::Escalated {
                        source: source.erased(),
                    })?;
                if sign != Sign::Positive {
                    return Err(cannot(
                        site.named,
                        "a round wall beside it is no longer along its boundary than the flat \
                         one next to it is thick",
                    ));
                }
            }
            let made = body
                .split_edge(edge, hold.at, site.tol)
                .map_err(site.rim_error())?;
            // The two pieces' half-edges on this side, as the rim walks them.
            let (first, second) = if forward {
                (he, made.he_plus)
            } else {
                (made.he_minus, he)
            };
            component.hes[i] = second;
            let piece = if hold.round_is_before {
                component.hes[round] = first;
                second
            } else {
                first
            };
            let rim = &mut component.rims[round];
            rim.pieces.push(made.new_edge);
            cut.kept_corners.push(KeptCorner {
                edge: edge_of(body, piece),
                vertex: made.vertex,
                corner: component.sources[i],
                cut: rim.edge,
            });
        }
        for (rim, &he) in component.rims.iter().zip(&component.hes) {
            if rim.pieces.len() > 1 {
                cut.cut_edges.push((edge_of(body, he), rim.edge));
            }
        }
    }
    Ok(())
}

/// The plane of the step `face`: its three corners', facing the way its
/// loop turns.
fn step<T: Decide>(body: &Body<T>, face: FaceKey) -> SquareEnd<T> {
    let hes = body.proven_face(face).half_edges();
    let at = |i: usize| point(body, start(body, hes[i]));
    let (a, b, c) = (at(0), at(1), at(2));
    crate::square_end::flat(a, (b - a).cross(c - a), b - a)
}

/// Whether the opened side of a rim whose end is one plane holds the
/// cavity's side in it: the end's loop there turns with its outward normal.
fn encloses<T: Decide>(
    body: &Body<T>,
    component: &Component<T>,
    end: &SquareEnd<T>,
    site: &Site<'_, T>,
) -> Result<bool, ShellError<T>> {
    let Surface::Plane { frame } = &end.surface else {
        unreachable!("asked of a plane")
    };
    let about = point(body, start(body, component.hes[0]));
    let area = crate::props::run_edges(body, &component.hes)
        .ok()
        .and_then(|edges| geom_brep::props::loop_vector_area(&edges, about).ok())
        .unwrap_or_else(|| unreachable!("a rim of lines and circles has an area"));
    let reach = component.rims.iter().fold(site.thickness, |r, rim| {
        let far = rim
            .carried
            .eval(geom_core::mid_param(rim.span.0, rim.span.1));
        r.max((far - about).norm())
    });
    let turns = end.sense.signed(frame.axis()).dot(area) / reach;
    decide(ShellRead::RimNesting, Margin::of(turns), site.band)
        .map(|sign| sign == Sign::Positive)
        .map_err(|source| ShellError::Escalated {
            source: source.erased(),
        })
}

/// **The curve two faces of the rim share**, from the source corner to the
/// cavity, `chord` the line between the two places, of length `length`: that
/// line between two planes, and else their section, an arc where a round
/// end meets a step or another end. Two ends that only touch have no
/// section to read, and share the line where both hold it.
fn across<T: Decide + crate::props::AtRestPolicy>(
    faces: [&Surface<T>; 2],
    chord: &Curve3<T>,
    length: T,
    site: &Site<'_, T>,
) -> Result<(Curve3<T>, T, T), ShellError<T>> {
    let zero = T::zero();
    let straight = (chord.clone(), zero, length);
    if faces.iter().all(|f| matches!(f, Surface::Plane { .. })) {
        return Ok(straight);
    }
    let places = (chord.eval(zero), chord.eval(length));
    section_arc(faces, (chord, length), places, site).or_else(|refusal| {
        // A chord of a surface of these kinds stands farthest off it about
        // its middle.
        let middle = chord.eval(geom_core::mid_param(zero, length));
        let holds = faces.iter().all(|face| {
            let off = geom_brep::implicit_residual(face, middle);
            matches!(
                decide(ShellRead::ChordOnEnd, Margin::of(off), site.band),
                Ok(Sign::Zero)
            )
        });
        if holds { Ok(straight) } else { Err(refusal) }
    })
}

/// The two faces of the cavity that `edge` is between.
fn walls_faces<T: Real>(body: &Body<T>, edge: EdgeKey) -> [FaceKey; 2] {
    let data = proven(&body.edges, edge, EntityId::Edge);
    [data.he_plus, data.he_minus].map(|he| body.face_of_linked(he))
}

/// Their surfaces.
fn walls_of<T: Real>(body: &Body<T>, edge: EdgeKey) -> [&Surface<T>; 2] {
    walls_faces(body, edge).map(|f| body.proven_face(f).expect_described())
}

/// **The arc of two surfaces' section from `from` to `to`**, on the branch
/// nearest the chord between them, of length `length`, and running with it.
fn section_arc<T: Decide + crate::props::AtRestPolicy>(
    faces: [&Surface<T>; 2],
    (chord, length): (&Curve3<T>, T),
    (from, to): (Point3<T>, Point3<T>),
    site: &Site<'_, T>,
) -> Result<(Curve3<T>, T, T), ShellError<T>> {
    let escalated = |source| ShellError::Escalated { source };
    let no_arc = || {
        cannot(
            site.named,
            "the ends of two walls beside it meet along a curve that is no arc of a conic",
        )
    };
    let span = (T::zero(), length);
    let region = crate::cover::arc_cover(chord, span).map_err(|_| no_arc())?;
    let region = geom_brep::Reach::Region(region);
    let section = crate::offset_derive::section_closed(
        faces[0],
        faces[1],
        (chord, span),
        &region,
        geom_brep::edge_extent_inf(chord, span.0, span.1),
        site.band,
    )
    .map_err(escalated)?;
    let arc = match section {
        Ok(arc) => arc,
        Err(crate::offset_derive::SectionVerdict::OpenConic { .. }) => {
            let [plane, cone] = if matches!(faces[0], Surface::Plane { .. }) {
                faces
            } else {
                [faces[1], faces[0]]
            };
            let refused = |error| match error {
                geom_brep::ConicArcError::Escalated(source) => escalated(source),
                _ => no_arc(),
            };
            let Ok(geom_brep::PlaneConeSection::OpenConic(conic)) =
                geom_brep::plane_cone_section(plane, cone, &region, site.band)
            else {
                return Err(no_arc());
            };
            let arc = conic
                .branch_at(chord.mid_point(span.0, span.1), site.band)
                .and_then(|branch| branch.arc(from, to, site.band))
                .map_err(refused)?;
            let Curve3::Nurbs(spline) = &arc else {
                unreachable!("an open conic's arc is a spline")
            };
            let (t0, t1) = spline.domain();
            return Ok((arc.clone(), T::from_f64(t0), T::from_f64(t1)));
        }
        Err(_) => return Err(no_arc()),
    };
    let start = arc.param_near(from, T::zero()).ok_or_else(no_arc)?;
    let end = arc.param_near(to, start).ok_or_else(no_arc)?;
    Ok((arc, start, end))
}

/// The description of `edge`, on `spec`'s curve, by the two surfaces its
/// faces are on.
fn on_pair<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (edge, sides): (EdgeKey, [FaceKey; 2]),
    pair: [(SurfaceKey, &Surface<T>); 2],
    spec: &EdgeCurveSpec<T>,
    declared: Option<MappedCurve<T>>,
    site: &Site<'_, T>,
) -> Result<EdgeDescriptionSpec<T>, ShellError<T>> {
    let span = (spec.param_start, spec.param_end);
    geom_brep::reask_pair(
        pair,
        &spec.carrier,
        span,
        crate::wedge_reach::wedge_reach_unfinished(body, sides, &spec.carrier, span, site.band)
            .bounds(),
        declared,
        site.band,
    )
    .map_err(|refusal| rim_seam_refusal(edge, refusal))
}

/// **Every face of the rim set on its surface**, each of its edges
/// described by the two surfaces it is between.
fn finish<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    components: &[Component<T>],
    faces: Vec<(FaceKey, SquareEnd<T>)>,
    cut: &RimNaming,
    site: &Site<'_, T>,
) -> Result<(), ShellError<T>> {
    let mut specs: Vec<(EdgeKey, EdgeCurveSpec<T>)> = Vec::new();
    let mut done: std::collections::BTreeSet<EdgeKey> = std::collections::BTreeSet::new();
    for &(face, _) in &faces {
        for he in body.proven_face(face).half_edges() {
            let edge = edge_of(body, he);
            if !done.insert(edge) {
                continue;
            }
            let sides = [face, body.face_of_linked(mate_of(body, he))];
            let keys = sides.map(|f| proven(&body.faces, f, EntityId::Face).surface);
            let mut spec = body
                .proven_edge(edge)
                .certified()
                .unwrap_or_else(|| unreachable!("{edge:?} was made with its curve"))
                .restated_spec();
            spec.description = if keys[0] == keys[1] {
                EdgeDescriptionSpec::wrap(keys[0])
            } else {
                let worn = |i: usize| {
                    faces.iter().find(|(f, _)| *f == sides[i]).map_or_else(
                        || body.proven_face(sides[i]).expect_described(),
                        |(_, end)| &end.surface,
                    )
                };
                let declared = components
                    .iter()
                    .flat_map(|c| &c.rims)
                    .find(|r| r.pieces.contains(&edge))
                    .and_then(|r| r.declared);
                // The edges across the rim are chords so far, and so is a
                // riser that lengthens a curved edge.
                if cut.struts.iter().any(|strut| strut.edge == edge)
                    || cut.risers.iter().any(|&(riser, _)| riser == edge)
                {
                    (spec.carrier, spec.param_start, spec.param_end) =
                        across([worn(0), worn(1)], &spec.carrier, spec.param_end, site)?;
                }
                let pair = [(keys[0], worn(0)), (keys[1], worn(1))];
                on_pair(body, (edge, sides), pair, &spec, declared, site)?
            };
            specs.push((edge, spec));
        }
    }
    let charts = faces
        .into_iter()
        .map(|(face, end)| Rechart::new(end.surface, face, end.sense))
        .collect();
    body.set_face_surfaces_describing(charts, &specs, site.tol)
        .map(drop)
        .map_err(site.rim_error())
}

/// **The walls beside `region` ended square at it**, `twins` its faces'
/// twins on the cavity.
pub(super) fn end_walls<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    region: &[FaceKey],
    twins: &[FaceKey],
    site: &Site<'_, T>,
    dead: &mut ShellRetired,
) -> Result<RimNaming, ShellError<T>> {
    let walls_edge = |he: &HeKey| {
        !region.contains(&body.face_of_linked(mate_of(body, *he)))
            && on_a_spline(body, edge_of(body, *he))
    };
    if region
        .iter()
        .any(|&f| body.proven_face(f).half_edges().iter().any(walls_edge))
    {
        return Err(cannot(site.named, NO_KIND));
    }
    let opened = bare(body, region, site.named, site.tol, dead)?;
    let inner = bare(body, twins, site.named, site.tol, dead)?;
    let mut components = components(body, opened, site)?;
    let mut cut = RimNaming {
        sources: region.to_vec(),
        ends: Vec::new(),
        ring_edges: Vec::new(),
        ring_vertices: Vec::new(),
        high_vertices: Vec::new(),
        risers: Vec::new(),
        struts: Vec::new(),
        kept_corners: Vec::new(),
        cut_edges: Vec::new(),
    };
    let placed = place(body, &mut components, site, &mut cut)?;
    for component in &components {
        for (rim, &he) in component.rims.iter().zip(&component.hes) {
            cut.ring_edges.push((rim.twin, rim.edge));
            let v = start(body, he);
            cut.ring_vertices.push((site.vertices[v], v));
        }
    }
    cut_mouths(body, &mut components, site, &mut cut)?;
    band(
        body,
        (opened, inner),
        &components,
        &placed,
        site,
        &mut cut,
        dead,
    )?;
    Ok(cut)
}
