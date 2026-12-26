//! **The ends of an opened shell's walls.**
//!
//! An opened face is no wall, so the walls beside it end, each square
//! along the edge it had with the opened face ([`crate::square_end`]).
//! Here the closed cavity's side of that face is cut to those ends:
//!
//! 1. the opened faces, and their twins on the cavity, each become one
//!    face with nothing but the rim for its boundary ([`bare`]);
//! 2. the cavity's rim moves to where each wall's end meets its inner
//!    side ([`place`]): each rim edge carried along its own wall's normal by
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
//! **Where the opened face runs smoothly into one of the two walls and stands
//! square to the other**, the square wall's end never crosses the cavity's edge
//! between them: it stands on the smooth wall's own rim edge
//! ([`Corner::Stand`]). There the opened side and the cavity share a vertex.
//! The square wall's end has the piece of that rim edge up to it, the smooth
//! wall's end has the rest, and no face stands between.

use geom::{Curve3, Surface};
use geom_brep::{
    EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, MappedCurve, implicit_outward_normal,
};
use geom_core::{Point3, Size, Vec3};

use super::*;
use crate::attach::{Rechart, Redescription};
use crate::euler::{FaceSurface, MefSite, MevSite, NewCurve};
use crate::euler_ring::MekrSite;
use crate::geometry::SurfaceKey;
use crate::square_end::{EndEdge, NoSquareEnd, SquareEnd, Swept, square_end};

/// A wall that ends at the rim, on the operand's edge `edge`.
struct Rim<T: Real> {
    edge: EdgeKey,
    twin: EdgeKey,
    /// The surface the wall's inner side is on.
    inner: SurfaceKey,
    end: SquareEnd<T>,
    /// The wall's face, and `edge`'s curve on it.
    wall: (Surface<T>, FaceSense),
    carrier: Curve3<T>,
    /// Whether the opened region's loop runs the way `edge` does.
    ahead: bool,
    /// `edge`'s curve carried in along the wall's normal, at its
    /// parameters.
    carried: Curve3<T>,
    /// The direction out of the wall across `edge`, at each end of `span`.
    out: [Vec3<T>; 2],
    /// `edge`'s own interval, as `he_plus` runs.
    span: (T, T),
    /// The authority `edge` was described by, kept across the move.
    declared: Option<MappedCurve<T>>,
}

/// Where the walls beside one corner of the rim end.
enum Corner<T: Real> {
    /// Both ends reach the cavity at one place, on the cavity's edges
    /// `along`, one between each two walls that meet there. `parts` where
    /// the ends are two faces.
    One {
        at: Point3<T>,
        along: Vec<EdgeKey>,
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
    },
    /// One wall's end stands on the next wall's rim edge at `on`, and never
    /// crosses the cavity's edge `along` between the two. The next wall's
    /// end reaches that edge at `foot`.
    Stand {
        on: Point3<T>,
        foot: Point3<T>,
        along: EdgeKey,
        /// Whether the end that stands on the other is the one before.
        before_stands: bool,
    },
}

/// What an edge with no square end refuses with.
const NO_KIND: &str = "a wall beside it ends along an edge that is neither straight nor a circle \
                       its surface turns with";

/// What a rim refuses with where its own surgery left it in a state this
/// cannot read on from.
const LOST: &str = "the rim could not be read back while its walls' ends were being cut, which is \
                    a fault of the kernel's";

/// The refusal of a rim this cannot build.
fn cannot<T: Real>(face: FaceKey, what: &'static str) -> ShellError<T> {
    ShellError::OpenFaceRimNotExpressible {
        face,
        what,
        recourse: None,
    }
}

/// A rim this cannot build, and what opens instead.
#[derive(Clone, Copy)]
enum Barred {
    /// Two walls end at different heights on a curved edge.
    UnevenOnACurve,
    /// A cone's slanted end stands off its neighbour's.
    UnevenOnACone,
    /// The walls' ends meet before the opening's middle.
    EndsMeet,
    /// A wall's face has the opened one's corner inside it.
    WallRises,
}

/// The refusal of a finished rim whose ends turned out to cross.
pub(super) fn ends_meet<T: Real>(face: FaceKey) -> ShellError<T> {
    Barred::EndsMeet.at(face)
}

impl Barred {
    fn at<T: Real>(self, face: FaceKey) -> ShellError<T> {
        let (what, recourse) = match self {
            Self::UnevenOnACurve => (
                "two walls beside it end at different heights, and the edge they share inside is \
                 curved, so no flat step closes the difference",
                "give the wall that leans there a stretch square to the opened face",
            ),
            Self::UnevenOnACone => (
                "a cone beside it is cut on a slant and ends beside a wall that ends at another \
                 height",
                "cut the opening square to the cone's axis",
            ),
            Self::EndsMeet => (
                "the ends of the walls beside it meet across the opening",
                "make the walls thinner, or the opening wider",
            ),
            Self::WallRises => (
                "a wall beside it stands up from its edge, so the end of the wall next to that \
                 one would run on inside it",
                "open the wall that stands up as well",
            ),
        };
        ShellError::OpenFaceRimNotExpressible {
            face,
            what,
            recourse: Some(recourse),
        }
    }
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
    body.proven_face(face).loops().map(|(k, ..)| k).collect()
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
    let stored = body.stored_curve(edge)?;
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart(surface),
        ..stored.restated_spec()
    };
    body.set_edge_curve(edge, spec, tol).map(drop)
}

/// `edge`, which two opened faces share, described by nothing but its own
/// path: it dies with them, and names neither meanwhile. A spline is a
/// chord meanwhile, and `None` is an edge with no such path.
fn unmoored<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Option<EdgeCurveSpec<T>> {
    let data = body.proven_edge(edge);
    let curve = data.certified()?;
    let (carrier, (t0, t1)) = (curve.carrier(), curve.params());
    if carrier.as_circle().is_some() {
        return EdgeCurveSpec::arc_of_circle(carrier.clone(), t0, t1);
    }
    let [a, b] = [data.record().he_plus, data.record().he_minus].map(|he| start(body, he));
    (a != b).then(|| EdgeCurveSpec::line_between(point(body, a), point(body, b)))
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
    // A rim edge goes onto its wall's surface, and an edge inside the region
    // onto none, so that no edge names a surface of the region's.
    let mut alive = region.to_vec();
    let sides = |body: &Body<T>, edge| {
        let data = proven(&body.edges, edge, EntityId::Edge);
        crate::readback::edge_sides_of(body, edge, data).faces()
    };
    for &face in region {
        for he in body.proven_face(face).half_edges() {
            let wall = body.face_of_linked(mate_of(body, he));
            let edge = edge_of(body, he);
            if region.contains(&wall) {
                let spec = unmoored(body, edge).ok_or_else(|| {
                    cannot(named, "a closed edge inside the opening is no circle")
                })?;
                body.set_edge_curve(edge, spec, tol).map_err(rim)?;
            } else {
                on_chart(body, edge, wall, tol).map_err(rim)?;
            }
        }
    }
    let worn: std::collections::BTreeSet<SurfaceKey> = region
        .iter()
        .map(|&face| proven(&body.faces, face, EntityId::Face).surface)
        .collect();
    for &face in region {
        let sense = proven(&body.faces, face, EntityId::Face).sense;
        body.set_face_surface(face, FaceSurface::Pending { sense })
            .map_err(rim)?;
    }
    dead.surfaces
        .extend(worn.into_iter().filter(|&k| body.surfaces.get(k).is_none()));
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
        let killed = body.kef(he).map_err(rim)?;
        dead.faces.push(killed.killed_face);
        dead.edges.push(killed.killed_edge);
        dead.loops.push(killed.killed_loop);
        alive.retain(|&f| f != dying);
    }
    // An edge the one face has on both its sides is no part of the rim. The
    // spurs die first, each with its tip, until none has one. What is left
    // parts a loop in two: a seam, or a slit to a hole.
    loop {
        let inside = twice_walked(body, kept);
        let Some(&[he1, he2]) = inside.first() else {
            break;
        };
        let ended = |&he: &HeKey| next_of(body, he) == mate_of(body, he);
        if let Some(back) = inside.iter().flatten().copied().find(|he| ended(he)) {
            let killed = body.kev(back).map_err(rim)?;
            dead.edges.push(killed.killed_edge);
            dead.vertices.push(killed.killed_vertex);
        } else {
            let made = body.kemr(he1, he2).map_err(rim)?;
            dead.edges.push(made.killed_edge);
        }
    }
    absorb_points(body, kept, named, tol, dead)?;
    debug_assert!(
        body.proven_face(kept).half_edges().iter().all(|&he| {
            let (a, b) = sides(body, edge_of(body, he));
            a != b
        }),
        "the region's own edges are gone"
    );
    Ok(kept)
}

/// **The loops of `face` that came down to a lone vertex are gone**: each is
/// where the opened faces close round a part of the body that is opened with
/// them. Its vertex is tied to a loop that has edges, and dies with the tie.
fn absorb_points<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    named: FaceKey,
    tol: Tol,
    dead: &mut ShellRetired,
) -> Result<(), ShellError<T>> {
    let rim = |error: EulerOpError| ShellError::Rim {
        face: named,
        error: error.from_driver(),
    };
    loop {
        let mut point_loop = None;
        let mut cycle = None;
        for r#loop in loops_of(body, face) {
            match proven(&body.loops, r#loop, EntityId::Loop).boundary {
                LoopBoundary::Empty { vertex } => {
                    point_loop = point_loop.or(Some((r#loop, vertex)));
                }
                LoopBoundary::Cycle { first } => cycle = cycle.or(Some(first)),
            }
        }
        let Some((lone, vertex)) = point_loop else {
            return Ok(());
        };
        let Some(at) = cycle else {
            return Err(cannot(named, "the opened faces leave no wall beside them"));
        };
        let on = start(body, at);
        let outer = proven(&body.faces, face, EntityId::Face).outer == lone;
        let (site, from, to) = if outer {
            let ring = at;
            (MekrSite::EmptyTarget { target: lone, ring }, vertex, on)
        } else {
            let target = at;
            (MekrSite::EmptyRing { target, ring: lone }, on, vertex)
        };
        let tie = EdgeCurveSpec::line_between(point(body, from), point(body, to));
        let made = body.mekr(site, tie, tol).map_err(rim)?;
        dead.loops.push(made.killed_ring);
        let toward = if outer { made.he_minus } else { made.he_plus };
        let killed = body.kev(toward).map_err(rim)?;
        dead.vertices.push(killed.killed_vertex);
    }
}

/// `edge`'s curve carried by `thickness` against the normal `normal` at its
/// parameter `at`, which keeps its parameters: a line moves along, and a
/// circle, whose normal keeps one angle to its axis, moves along the axis
/// and closes in on it. `None` for any other curve, and for a circle that
/// closes past the axis.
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
        let curve = body.stored_curve(edge).map_err(site.rim_error())?;
        let span = curve.params();
        let at = geom_core::mid_param(span.0, span.1);
        let end = square_end(
            (surface, sense),
            &EndEdge {
                carrier: curve.carrier(),
                at,
                span,
                along: data.record().he_plus == mate,
            },
            site.thickness,
            site.band,
        )
        .map_err(|why| refused(why, site))?;
        let normal = implicit_outward_normal(surface, sense, curve.carrier().eval(at)).vec();
        let carried = end
            .swept
            .as_ref()
            .map(|swept| swept.inner().clone())
            .or_else(|| carried(curve.carrier(), at, normal, site.thickness))
            .ok_or_else(|| Barred::EndsMeet.at(site.named))?;
        // The way out of the wall at each end of the edge.
        let out = [span.0, span.1].map(|t| {
            let normal = implicit_outward_normal(surface, sense, curve.carrier().eval(t)).vec();
            let forward = curve.carrier().deriv(t).normalize();
            let ahead = if data.record().he_plus == mate {
                forward
            } else {
                -forward
            };
            ahead.cross(normal)
        });
        let twin = site.edges[edge];
        let inner_wall = [proven(&body.edges, twin, EntityId::Edge)]
            .into_iter()
            .flat_map(|d| [d.he_plus, d.he_minus])
            .map(|he| body.face_of_linked(he))
            .map(|f| proven(&body.faces, f, EntityId::Face).surface)
            .find(|&k| body.surfaces.get(k).is_some_and(|s| s.described().is_ok()))
            .ok_or_else(|| cannot(site.named, LOST))?;
        Ok(Rim {
            edge,
            twin,
            inner: inner_wall,
            end,
            wall: (surface.clone(), sense),
            carrier: curve.carrier().clone(),
            ahead: data.record().he_plus == he,
            carried,
            out,
            span,
            declared: match curve.restated_description() {
                EdgeDescriptionSpec::OnPair { declared, .. }
                | EdgeDescriptionSpec::Chart { declared, .. } => declared,
                _ => None,
            },
        })
    };
    loops_of(body, opened)
        .into_iter()
        .map(|r#loop| cycle_of(body, r#loop).into_iter().map(read).collect())
        .collect()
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
    // Where each wall's end stands over the corner.
    let forward = |he: HeKey| proven(&body.edges, edge_of(body, he), EntityId::Edge).he_plus == he;
    let of_span = |rim: &Rim<T>, last: bool| {
        if last {
            (rim.carried.eval(rim.span.1), rim.out[1])
        } else {
            (rim.carried.eval(rim.span.0), rim.out[0])
        }
    };
    let (reached, out_before) = of_span(before, forward(arriving));
    let (starts, out_after) = of_span(after, !forward(leaving));
    let twin = site.vertices[start(body, leaving)];
    // The cavity's edge under one of them, and its parameter at the corner.
    let under = |he: HeKey| {
        let along = site.edges[edge_of(body, he)];
        let curve = body.stored_curve(along).map_err(site.rim_error())?;
        let first = proven(&body.edges, along, EntityId::Edge).he_plus;
        let (t0, t1) = curve.params();
        let starts = start(body, first) == twin;
        Ok::<_, ShellError<T>>((along, curve, if starts { t0 } else { t1 }, starts))
    };
    let (Some(&by_after), Some(&by_before)) = (kept.first(), kept.last()) else {
        return Ok(Corner::One {
            at: reached,
            along: Vec::new(),
            parts,
        });
    };
    // Each end faces out of its own wall, and that wall's edge with the next
    // leaves the opening into it, unless the wall turns round the corner.
    for (out, edge) in [(out_before, by_before), (out_after, by_after)] {
        let (_, curve, here, starts) = under(edge)?;
        let runs = curve.carrier().deriv(here).normalize();
        let leaves = if starts { runs } else { -runs };
        if sign(ShellRead::WallRises, out.dot(leaves) * site.thickness, site)? == Sign::Positive {
            return Err(Barred::WallRises.at(site.named));
        }
    }
    // A corner that both walls' ends reach at one point needs no root: the
    // point is on both inner walls, so on the edge between them. A wall
    // between the two has no end, so it has to hold the point as well.
    let met = sign(ShellRead::EndsMeet, (starts - reached).norm(), site)? == Sign::Zero;
    let [edge] = kept[..] else {
        let here = point(body, start(body, leaving));
        let mut held = met;
        for &he in &kept[1..] {
            let wall = body.proven_face(body.face_of_linked(he));
            let surface = wall.expect_described();
            held = held && geom_brep::is_analytic(surface);
            if held {
                let normal = implicit_outward_normal(surface, wall.record().sense, here).vec();
                let off = (here - normal * site.thickness - reached).norm();
                held = sign(ShellRead::EndsMeet, off, site)? == Sign::Zero;
            }
        }
        return if held {
            Ok(Corner::One {
                at: reached,
                along: kept
                    .iter()
                    .map(|&he| site.edges[edge_of(body, he)])
                    .collect(),
                parts,
            })
        } else {
            Err(cannot(
                site.named,
                "three walls or more meet at a corner of its boundary and their ends stand apart \
                 there",
            ))
        };
    };
    let (along, curve, here, inward) = under(edge)?;
    let (carrier, span) = (curve.carrier(), curve.params());
    let near = carrier.param_near(reached, here).unwrap_or(here);
    let root = |end: &SquareEnd<T>| -> Result<Option<Point3<T>>, ShellError<T>> {
        // A cylinder's patch is as good as a flat end here: its inner side is
        // in one plane, and the edge is on the wall's inner cylinder, along
        // it.
        let inner = match &end.swept {
            Some(Swept::Cylinder(swept)) => Some(swept.inner_plane()),
            Some(Swept::Cone(_)) => return Err(Barred::UnevenOnACone.at(site.named)),
            None => None,
        };
        let surface = inner.as_ref().unwrap_or(&end.surface);
        crate::offset_derive::analytic_root(surface, carrier, near, (carrier, span), site.band)
            .map(|root| root.ok().map(|t| carrier.eval(t)))
            .map_err(|source| ShellError::Escalated { source })
    };
    let (p, q) = if met {
        (reached, starts)
    } else {
        match (root(&before.end)?, root(&after.end)?) {
            (Some(p), Some(q)) => (p, q),
            (None, Some(foot)) if stands(body, (before, reached), after, leaving, site)? => {
                return Ok(Corner::Stand {
                    on: reached,
                    foot,
                    along,
                    before_stands: true,
                });
            }
            (Some(foot), None)
                if stands(body, (after, starts), before, mate_of(body, arriving), site)? =>
            {
                return Ok(Corner::Stand {
                    on: starts,
                    foot,
                    along,
                    before_stands: false,
                });
            }
            // A spline is cut at its ends, and an end that stops level with
            // the opened face crosses it at one.
            _ if matches!(carrier, Curve3::Nurbs(_)) => {
                return Err(Barred::UnevenOnACurve.at(site.named));
            }
            _ => {
                return Err(cannot(
                    site.named,
                    "the end of a wall beside it does not cross the edge that wall has with the \
                     next one",
                ));
            }
        }
    };
    if decide(ShellRead::EndsMeet, Margin::of((q - p).norm()), site.band).map_err(|source| {
        ShellError::Escalated {
            source: source.erased(),
        }
    })? == Sign::Zero
    {
        return Ok(Corner::One {
            at: p,
            along: vec![along],
            parts,
        });
    }
    if carrier.as_line().is_none() {
        return Err(Barred::UnevenOnACurve.at(site.named));
    }
    // Into the walls, away from the opening.
    let at = |place: Point3<T>| carrier.param_near(place, near).unwrap_or(near);
    let run = (at(q) - at(p)) * carrier.deriv(near).norm();
    let run = if inward { run } else { -run };
    let deeper = sign(ShellRead::DeeperEnd, run, site)?;
    Ok(Corner::Step {
        before: p,
        after: q,
        along,
        before_is_high: deeper == Sign::Positive,
    })
}

/// **Whether the end of `high` stands on the rim edge of `low`**, the next
/// wall: `at`, where it reaches its own inner side over the corner, is on that
/// edge, short of its far corner. `from` runs that edge from the corner.
///
/// Read of flat walls' flat ends along straight edges alone: the two ends
/// then meet in a line, from `at` to where the lower one ends.
fn stands<T: Decide>(
    body: &Body<T>,
    (high, at): (&Rim<T>, Point3<T>),
    low: &Rim<T>,
    from: HeKey,
    site: &Site<'_, T>,
) -> Result<bool, ShellError<T>> {
    let flat = |s: &Surface<T>| matches!(s, Surface::Plane { .. });
    let inner = body
        .surfaces
        .get(high.inner)
        .and_then(|s| s.described().ok());
    let straight = low.carried.as_line().is_some() && high.carried.as_line().is_some();
    if !straight || !inner.is_some_and(flat) || !flat(&low.end.surface) || !flat(&high.end.surface)
    {
        return Ok(false);
    }
    let (corner, far) = (
        point(body, start(body, from)),
        point(body, start(body, mate_of(body, from))),
    );
    let along = (far - corner).normalize();
    let up = (at - corner).dot(along);
    let off = (at - corner - along * up).norm();
    Ok(sign(ShellRead::EndStands, off, site)? == Sign::Zero
        && sign(ShellRead::RimRuns, up, site)? == Sign::Positive
        && sign(ShellRead::RimRuns, (far - at).dot(along), site)? == Sign::Positive)
}

/// The sign of `length`, or the refusal where it is in the band.
fn sign<T: Decide>(read: ShellRead, length: T, site: &Site<'_, T>) -> Result<Sign, ShellError<T>> {
    decide(read, Margin::of(length), site.band).map_err(|source| ShellError::Escalated {
        source: source.erased(),
    })
}

/// The region the carried edge of `rim` is in.
fn cover_of<T: Decide>(rim: &Rim<T>) -> Option<geom::cover::Cover<T>> {
    let over = geom::cover::ParamWindow::new(rim.span.0, rim.span.1);
    rim.carried.cover_over(over).ok()
}

/// A ball that holds the carried edges of `rims`.
fn ball_of<'a, T: Decide>(rims: impl IntoIterator<Item = &'a Rim<T>>) -> geom_brep::ExtentBall<T> {
    let held: Vec<_> = rims
        .into_iter()
        .map(|r| geom_brep::ExtentBall::of_covered(cover_of(r).as_ref()))
        .collect();
    geom_brep::ExtentBall::enclosing(&held).unwrap_or_else(|| unreachable!("a rim has an edge"))
}

/// Whether two walls' ends at one corner lie on one surface. Two patches do
/// where they run along one plane's cut of one wall: the point where the
/// edge is parted is no corner of either.
fn one_surface<T: Decide>(
    a: &Rim<T>,
    b: &Rim<T>,
    site: &Site<'_, T>,
) -> Result<bool, ShellError<T>> {
    if core::ptr::eq(a, b) {
        return Ok(true);
    }
    let untold = || {
        cannot(
            site.named,
            "whether two neighbouring walls beside it end on one surface could not be told",
        )
    };
    let ball = ball_of([a, b]);
    let related = |a: (&Surface<T>, FaceSense), b: (&Surface<T>, FaceSense)| {
        let desc = |(surface, sense)| {
            crate::face_normal::carrier_desc_facing(sense, surface).ok_or_else(untold)
        };
        geom_brep::carrier_eq(
            &desc(a)?,
            &desc(b)?,
            &geom_brep::ConsumedExtent::new(ball),
            site.band,
        )
        .map_err(|error| match error {
            geom_brep::CarrierEqError::Escalated { diag, .. } => {
                ShellError::Escalated { source: diag }
            }
            _ => untold(),
        })
    };
    let same = geom_brep::CarrierRelation::SameOriented;
    if a.end.swept.is_none() && b.end.swept.is_none() {
        let (a, b) = (&a.end, &b.end);
        return Ok(related((&a.surface, a.sense), (&b.surface, b.sense))? == same);
    }
    let (Curve3::Ellipse(cut_a), Curve3::Ellipse(cut_b)) = (&a.carrier, &b.carrier) else {
        return Ok(false);
    };
    if a.end.swept.is_none() || b.end.swept.is_none() {
        return Ok(false);
    }
    if related((&a.wall.0, a.wall.1), (&b.wall.0, b.wall.1))? != same {
        return Ok(false);
    }
    let plane = |cut: &geom::Ellipse<T>, carrier: &Curve3<T>| {
        crate::square_end::flat(carrier.eval(T::zero()), cut.axis(), cut.plane_basis().0).surface
    };
    let (on_a, on_b) = (plane(cut_a, &a.carrier), plane(cut_b, &b.carrier));
    let faces = related((&on_a, FaceSense::ALONG), (&on_b, FaceSense::ALONG))?;
    Ok(matches!(
        faces,
        geom_brep::CarrierRelation::SameOriented | geom_brep::CarrierRelation::SameOpposite
    ))
}

/// **The end that `run`, neighbouring rims whose ends lie on one surface, has
/// for its one face.** An end of a kind with no bounds is the first's. A patch
/// has the whole run's length: it is the first edge's, carried on by the turns
/// of the others, which are arcs of the same ellipse.
fn end_of<T: Decide>(run: &[&Rim<T>], site: &Site<'_, T>) -> Result<SquareEnd<T>, ShellError<T>> {
    let first = run[0];
    if first.end.swept.is_none() || run.len() == 1 {
        return Ok(first.end.clone());
    }
    let more = run[1..]
        .iter()
        .fold(T::zero(), |sum, rim| sum + (rim.span.1 - rim.span.0));
    let span = if first.ahead {
        (first.span.0, first.span.1 + more)
    } else {
        (first.span.0 - more, first.span.1)
    };
    square_end(
        (&first.wall.0, first.wall.1),
        &EndEdge {
            carrier: &first.carrier,
            at: geom_core::mid_param(span.0, span.1),
            span,
            along: !first.ahead,
        },
        site.thickness,
        site.band,
    )
    .map_err(|why| refused(why, site))
}

/// The refusal of an edge that has no square end.
fn refused<T: Decide>(why: NoSquareEnd, site: &Site<'_, T>) -> ShellError<T> {
    match why {
        NoSquareEnd::NoKind => cannot(site.named, NO_KIND),
        NoSquareEnd::Undecided(source) => ShellError::Escalated { source },
    }
}

fn next_of<T: Real>(body: &Body<T>, he: HeKey) -> HeKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).next
}

/// Where a wall's rim edge and the cavity's corners go.
struct RimRun<T: Real> {
    /// The operand's rim half-edges, in the rim's order, and each one's
    /// wall.
    hes: Vec<HeKey>,
    rims: Vec<Rim<T>>,
    /// The corner each half-edge starts at.
    corners: Vec<Corner<T>>,
    /// The operand's vertex at each corner.
    sources: Vec<VertexKey>,
    /// Where each corner's strut leaves the opened side: the half-edge that
    /// starts there.
    struts_at: Vec<HeKey>,
}

/// The rim of `opened`, each loop with its corners, read before anything
/// moves.
fn components<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    opened: FaceKey,
    site: &Site<'_, T>,
) -> Result<Vec<RimRun<T>>, ShellError<T>> {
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
            Ok(RimRun {
                sources: hes.iter().map(|&he| start(body, he)).collect(),
                struts_at: hes.clone(),
                hes,
                rims,
                corners,
            })
        })
        .collect()
}

/// The cavity's side of one component, once its rim has moved: for each
/// corner, the vertex the end before it stops at and the one the end after
/// it starts at.
type Places = Vec<(VertexKey, VertexKey)>;

/// The cavity's rim edge under the wall `high`, cut in two at the corner
/// `(w, source)`: the vertex between the two, and the piece from `w` to it.
fn split_riser<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    high: &mut Rim<T>,
    (w, source): (VertexKey, VertexKey),
    site: &Site<'_, T>,
    cut: &mut RimNaming,
) -> Result<(VertexKey, EdgeKey), ShellError<T>> {
    let twin = high.twin;
    let from_here = start(body, proven(&body.edges, twin, EntityId::Edge).he_plus) == w;
    let rim = site.rim_error();
    let (t0, t1) = body.stored_curve(twin).map_err(&rim)?.params();
    let made = body
        .split_edge(twin, geom_core::mid_param(t0, t1), site.tol)
        .map_err(&rim)?;
    let riser = if from_here {
        high.twin = made.new_edge;
        twin
    } else {
        made.new_edge
    };
    cut.high_vertices.push((made.vertex, source));
    cut.risers.push((riser, source));
    Ok((made.vertex, riser))
}

/// **The cavity's rim moved to where the walls' ends meet it** (module
/// docs, step 2).
fn place<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    components: &mut [RimRun<T>],
    site: &Site<'_, T>,
    cut: &mut RimNaming,
) -> Result<Vec<Places>, ShellError<T>> {
    let rim = site.rim_error();
    // The vertices that go to each place: two only where they are to be one.
    let mut moves: Vec<(Vec<VertexKey>, Point3<T>)> = Vec::new();
    // Each riser: its edge, the inner wall it is on, and its two places as
    // the edge runs.
    let mut risers: Vec<(EdgeKey, SurfaceKey)> = Vec::new();
    // Each cavity edge between two walls that ends at the rim.
    let mut walls: Vec<EdgeKey> = Vec::new();
    // Each piece an end took of the next wall's rim edge, and that edge.
    let mut taken: Vec<(EdgeKey, EdgeKey)> = Vec::new();
    let mut placed = Vec::with_capacity(components.len());
    for component in components.iter_mut() {
        let n = component.hes.len();
        let mut places = Places::with_capacity(n);
        for i in 0..n {
            let source = component.sources[i];
            let w = site.vertices[source];
            match component.corners[i] {
                Corner::One { at, ref along, .. } => {
                    moves.push((vec![w], at));
                    walls.extend(along);
                    places.push((w, w));
                }
                Corner::Step {
                    before,
                    after,
                    along,
                    before_is_high,
                } => {
                    let high = if before_is_high { (i + n - 1) % n } else { i };
                    let (top_vertex, riser) =
                        split_riser(body, &mut component.rims[high], (w, source), site, cut)?;
                    risers.push((riser, component.rims[high].inner));
                    walls.push(along);
                    let (top, bottom) = if before_is_high {
                        (before, after)
                    } else {
                        (after, before)
                    };
                    moves.push((vec![top_vertex], top));
                    moves.push((vec![w], bottom));
                    places.push(if before_is_high {
                        (top_vertex, w)
                    } else {
                        (w, top_vertex)
                    });
                }
                Corner::Stand {
                    on,
                    foot,
                    along,
                    before_stands,
                } => {
                    let j = (i + n - 1) % n;
                    let (high, low) = if before_stands { (j, i) } else { (i, j) };
                    let (top_vertex, riser) =
                        split_riser(body, &mut component.rims[high], (w, source), site, cut)?;
                    risers.push((riser, component.rims[high].inner));
                    walls.push(along);
                    // The lower wall's rim edge starts at the end that stands
                    // on it, and the piece before that is the end's.
                    let leaves = if before_stands {
                        component.hes[i]
                    } else {
                        mate_of(body, component.hes[j])
                    };
                    let run = MevSite::Fan {
                        he1: leaves,
                        he2: next_of(body, mate_of(body, leaves)),
                    };
                    let piece = body
                        .mev_null(run, crate::null::NewVertexSide::Above)
                        .map_err(&rim)?;
                    if !before_stands {
                        component.struts_at[i] = if body.face_of_linked(piece.he_plus)
                            == body.face_of_linked(component.hes[i])
                        {
                            piece.he_plus
                        } else {
                            piece.he_minus
                        };
                    }
                    walls.push(component.rims[low].edge);
                    taken.push((piece.edge, component.rims[low].edge));
                    cut.struts.push(RimStrut {
                        edge: piece.edge,
                        corner: source,
                        beside: vec![component.rims[high].edge],
                    });
                    moves.push((vec![w], foot));
                    moves.push((vec![top_vertex, piece.vertex], on));
                    places.push((top_vertex, top_vertex));
                }
            }
        }
        placed.push(places);
    }
    for (moved, at) in moves {
        body.move_vertices(&moved, at)
            .ok_or_else(|| cannot(site.named, LOST))?;
    }
    let ends = |body: &Body<T>, edge: EdgeKey| {
        let data = proven(&body.edges, edge, EntityId::Edge);
        [data.he_plus, data.he_minus].map(|he| point(body, start(body, he)))
    };
    for component in components.iter_mut() {
        for r in &mut component.rims {
            let [a, b] = ends(body, r.twin);
            let at = |p, near| {
                // A cone's patch ends where its own edge does, and its spline
                // has no parameter to read a point at.
                r.carried.param_near(p, near).unwrap_or(near)
            };
            let (from, to) = (at(a, r.span.0), at(b, r.span.1));
            let length = (to - from) * r.carried.deriv(from).norm();
            if sign(ShellRead::RimRuns, length, site)? != Sign::Positive {
                return Err(Barred::EndsMeet.at(site.named));
            }
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart(r.inner),
                carrier: r.carried.clone(),
                param_start: from,
                param_end: to,
            };
            body.set_edge_curve(r.twin, spec, site.tol).map_err(&rim)?;
            // At a corner that turns into the opening a patch runs on past
            // its edge, to where the inner walls meet.
            if let Some(Swept::Cylinder(swept)) = &r.end.swept {
                let past = |over: T| {
                    let over = over * r.carried.deriv(from).norm();
                    sign(ShellRead::RimRuns, over, site).map(|s| s == Sign::Positive)
                };
                let (before, after) = (past(r.span.0 - from)?, past(to - r.span.1)?);
                if before || after {
                    let span = (
                        if before { from } else { r.span.0 },
                        if after { to } else { r.span.1 },
                    );
                    r.end.surface = swept
                        .surface(span, site.band)
                        .ok_or_else(|| cannot(site.named, NO_KIND))?;
                }
            }
        }
    }
    for (edge, inner) in risers {
        let [a, b] = ends(body, edge);
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(inner),
            ..EdgeCurveSpec::line_between(a, b)
        };
        body.set_edge_curve(edge, spec, site.tol).map_err(&rim)?;
    }
    for (piece, of) in taken {
        let data = body.proven_edge(of);
        let wall = [data.record().he_plus, data.record().he_minus]
            .map(|he| proven(&body.faces, body.face_of_linked(he), EntityId::Face).surface)
            .into_iter()
            .find(|&k| body.surfaces.get(k).is_some_and(|s| s.described().is_ok()))
            .ok_or_else(|| cannot(site.named, LOST))?;
        let [a, b] = ends(body, piece);
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(wall),
            ..EdgeCurveSpec::line_between(a, b)
        };
        body.set_edge_curve(piece, spec, site.tol).map_err(&rim)?;
    }
    for edge in walls {
        let mut spec = body.stored_curve(edge).map_err(&rim)?.restated_spec();
        let [a, b] = ends(body, edge);
        let near = (spec.param_start, spec.param_end);
        // A spline has no parameter to read a point at, and its end is kept
        // where the root was read: at the vertex.
        let start = spec.carrier.param_near(a, near.0).unwrap_or(near.0);
        let end = spec.carrier.param_near(b, near.1).unwrap_or(near.1);
        crate::offset_restate::respan(&mut spec, (start, end));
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
    components: &[RimRun<T>],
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
                .ok_or_else(|| cannot(site.named, LOST))
        };
        let under = body.face_of_linked(twin(body, 0)?);
        let splits: Vec<usize> = (0..n)
            .filter(|&i| !matches!(component.corners[i], Corner::One { parts: false, .. }))
            .collect();
        let edges = |from: usize, to: usize| -> Vec<EdgeKey> {
            let count = if to > from { to - from } else { to + n - from };
            (0..count)
                .map(|k| component.rims[(from + k) % n].edge)
                .collect()
        };
        let end = |from: usize, to: usize| {
            let count = if to > from { to - from } else { to + n - from };
            let run: Vec<_> = (0..count)
                .map(|k| &component.rims[(from + k) % n])
                .collect();
            end_of(&run, site)
        };
        let whole = splits.is_empty().then(|| component.rims[0].end.clone());
        let facing = whole.as_ref().and_then(|end| match &end.surface {
            Surface::Plane { frame } => Some(end.sense.signed(frame.axis())),
            _ => None,
        });
        // On a plane the ring is the loop the other holds.
        let (host, guest) = match facing {
            Some(outward) if !encloses(body, component, outward, site)? => (under, outer),
            _ => (outer, under),
        };
        let fused = body.kfmrh(host, guest).map_err(&rim)?;
        // Any other face of either side was made here.
        dead.faces
            .extend([opened, inner].into_iter().filter(|&f| f == guest));
        dead.surfaces.extend(fused.killed_surface);
        dead.shells.extend(fused.killed_shell);
        if facing.is_some() {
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
            component.struts_at[anchor],
            from(body, twin(body, 0)?, places[anchor].1),
        );
        let stood = |i: usize| matches!(component.corners[i], Corner::Stand { .. });
        let curve = if stood(anchor) {
            NewCurve::Joint
        } else {
            NewCurve::Given(strut(body, target, ring))
        };
        let first = body
            .mekr(MekrSite::Cycles { target, ring }, curve, site.tol)
            .map_err(&rim)?;
        dead.loops.push(first.killed_ring);
        // A joint has the cavity's vertex and the opened side's on one point,
        // and goes: the two are one vertex, the cavity's.
        let close = |body: &mut Body<T>, [a, b]: [HeKey; 2], onto: VertexKey| {
            let he = if start(body, a) == onto { a } else { b };
            body.kev_describing(he, &[], site.tol)
                .map(drop)
                .map_err(&rim)
        };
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
        if stood(anchor) {
            close(body, [first.he_plus, first.he_minus], before)?;
        } else {
            cut.struts.push(leaving(first.edge, anchor, sides));
        }
        if splits.is_empty() {
            cut.ends.push(RimEnd {
                face: host,
                edges: edges(0, 0),
                outside: false,
            });
            faces.push((host, end(0, 0)?));
            continue;
        }
        let chord = |body: &mut Body<T>, he1: HeKey, he2: HeKey| {
            let spec = strut(body, he1, he2);
            body.mef(MefSite::Chords { he1, he2 }, spec, pending(), site.tol)
                .map(|made| (made.face, made.edge))
                .map_err(&rim)
        };
        for pair in splits.windows(2) {
            let (i, j) = (pair[0], pair[1]);
            let (before, after) = places[j];
            let leaves = component.struts_at[j];
            let he = from(body, leaves, before);
            let face = if stood(j) {
                let site_of = MefSite::Chords {
                    he1: he,
                    he2: leaves,
                };
                let made = body
                    .mef(site_of, NewCurve::Joint, pending(), site.tol)
                    .map_err(&rim)?;
                close(body, [made.he_plus, made.he_minus], before)?;
                made.face
            } else {
                let (face, edge) = chord(body, he, leaves)?;
                cut.struts.push(leaving(edge, j, [true, before == after]));
                face
            };
            cut.ends.push(RimEnd {
                face,
                edges: edges(i, j),
                outside: false,
            });
            faces.push((face, end(i, j)?));
            if before != after {
                let he = from(body, component.hes[j], after);
                let (face, edge) = chord(body, he, component.hes[j])?;
                cut.struts.push(leaving(edge, j, [false, true]));
                let end = step(body, face);
                cut.ends.push(RimEnd {
                    face,
                    edges: Vec::new(),
                    outside: false,
                });
                faces.push((face, end));
            }
        }
        if before != after {
            let he = from(body, first.he_plus, before);
            let (face, edge) = chord(body, first.he_plus, he)?;
            cut.struts.push(leaving(edge, anchor, [true, false]));
            let end = step(body, face);
            cut.ends.push(RimEnd {
                face,
                edges: Vec::new(),
                outside: false,
            });
            faces.push((face, end));
        }
        let last = splits[splits.len() - 1];
        cut.ends.push(RimEnd {
            face: host,
            edges: edges(last, anchor),
            outside: false,
        });
        faces.push((host, end(last, anchor)?));
    }
    finish(body, components, faces, site)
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
/// cavity's side in it: the end's loop there turns with `outward`, its normal.
fn encloses<T: Decide>(
    body: &Body<T>,
    component: &RimRun<T>,
    outward: Vec3<T>,
    site: &Site<'_, T>,
) -> Result<bool, ShellError<T>> {
    let about = point(body, start(body, component.hes[0]));
    // How far the loop goes from there: its edges' covers' own bound.
    let far = component
        .rims
        .iter()
        .filter_map(cover_of)
        .fold(site.thickness, |far, held| {
            far.max(held.farthest_from(&geom::cover::Site::Point(about)))
        });
    let area = crate::props::run_edges(body, &component.hes)
        .ok()
        .and_then(|edges| geom_brep::props::loop_vector_area(&edges, about).ok())
        .unwrap_or_else(|| unreachable!("a rim of lines and circles has an area"));
    sign(ShellRead::RimNesting, outward.dot(area) / far, site).map(|s| s == Sign::Positive)
}

/// **The curve two faces of the rim share**, between the source corner and
/// the cavity, `chord` the line between the two places, of length `length`: that
/// line between two planes, and else their section, an arc where a round
/// end meets a step or another end. A patch, `swept`, has it for a ruling,
/// or is cut by the step's plane, which stands along its cylinder's axis. Two ends that only touch have no
/// section to read, and share the line where both hold it.
fn across<T: Decide + crate::props::AtRestPolicy>(
    faces: [&Surface<T>; 2],
    swept: Option<&Swept<T>>,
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
    if let Some(Swept::Cone(_)) = swept {
        // A cone's patch ends at a corner only by one of its rulings.
        return Ok(straight);
    }
    if let Some(Swept::Cylinder(swept)) = swept {
        // It is a ruling where either place is the other's, carried in.
        let rules = |outer: Point3<T>, inner: Point3<T>| {
            let off = (swept.inward(outer) - inner).norm();
            sign(ShellRead::ChordOnEnd, off, site).map(|s| s == Sign::Zero)
        };
        if rules(places.0, places.1)? || rules(places.1, places.0)? {
            return Ok(straight);
        }
        return swept
            .cut_upright(places.0, places.1)
            .map(|curve| (curve, zero, T::one()))
            .ok_or_else(|| cannot(site.named, NO_KIND));
    }
    section_arc(faces, (chord, length), places, site).or_else(|refusal| {
        // A chord of a surface of these kinds stands farthest off it about
        // its middle.
        let middle = chord.eval(geom_core::mid_param(zero, length));
        for face in faces {
            let off = geom_brep::implicit_residual(face, middle);
            if sign(ShellRead::ChordOnEnd, off, site)? != Sign::Zero {
                return Err(refusal);
            }
        }
        Ok(straight)
    })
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
    // cover-reader: refuses — the reach the section is read over: a bigger one asks more of the
    // surfaces' verdict, which refuses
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
            // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — a knot
            return Ok((arc.clone(), T::from_f64(t0), T::from_f64(t1)));
        }
        Err(_) => return Err(no_arc()),
    };
    let start = arc.param_near(from, T::zero()).ok_or_else(no_arc)?;
    let end = arc.param_near(to, start).ok_or_else(no_arc)?;
    Ok((arc, start, end))
}

/// **Every face of the rim set on its surface**, each of its edges
/// described by the two surfaces it is between.
fn finish<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    components: &[RimRun<T>],
    faces: Vec<(FaceKey, SquareEnd<T>)>,
    site: &Site<'_, T>,
) -> Result<(), ShellError<T>> {
    let mut specs: Vec<(EdgeKey, Redescription<T>)> = Vec::new();
    let mut done: std::collections::BTreeSet<EdgeKey> = std::collections::BTreeSet::new();
    for &(face, _) in &faces {
        for he in body.proven_face(face).half_edges() {
            let edge = edge_of(body, he);
            if !done.insert(edge) {
                continue;
            }
            let sides = [face, body.face_of_linked(mate_of(body, he))];
            let keys = sides.map(|f| proven(&body.faces, f, EntityId::Face).surface);
            let stored = body.stored_curve(edge).map_err(site.rim_error())?;
            let mut spec = stored.restated_spec();
            // The edges the rim made are chords so far; the rest keep their
            // curves.
            let made =
                keys[0] != keys[1] && faces.iter().filter(|(f, _)| sides.contains(f)).count() == 2;
            let listed = |spec: EdgeCurveSpec<T>| {
                if made {
                    Redescription::TakesCurve(spec)
                } else {
                    Redescription::KeepsCurve(spec.description)
                }
            };
            spec.description = if keys[0] == keys[1] {
                let end = faces
                    .iter()
                    .find(|(f, _)| *f == sides[0])
                    .map(|(_, end)| end);
                match end.and_then(|end| end.surface.spline_chart()) {
                    // A patch round the whole rim starts at the rim's one
                    // corner, and runs across from the opened side.
                    Some(net) => EdgeDescriptionSpec::Chart {
                        surface: keys[0],
                        image: Some(Box::new(geom_brep::Pcurve::iso_column(
                            net.knot_values_u().domain().0,
                            net.knot_values_v().domain(),
                            (spec.param_start, spec.param_end),
                        ))),
                        wrap: true,
                        declared: None,
                    },
                    None => EdgeDescriptionSpec::wrap(keys[0]),
                }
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
                    .find(|r| r.edge == edge)
                    .and_then(|r| r.declared);
                if made {
                    let swept = faces
                        .iter()
                        .filter(|(f, _)| sides.contains(f))
                        .find_map(|(_, end)| end.swept.as_ref());
                    (spec.carrier, spec.param_start, spec.param_end) = across(
                        [worn(0), worn(1)],
                        swept,
                        &spec.carrier,
                        spec.param_end,
                        site,
                    )?;
                }
                let span = (spec.param_start, spec.param_end);
                if !geom_brep::must_carry_reads(worn(0), worn(1)) {
                    // A patch's edges are what its two faces were cut to.
                    let pair = geom_brep::SurfacePair::new(keys[0], keys[1]);
                    spec.description = if made {
                        EdgeDescriptionSpec::OnPair { pair, declared }
                    } else {
                        EdgeDescriptionSpec::Intersection {
                            pair,
                            selector: geom_brep::CurveSelector::Witness(
                                spec.carrier.mid_point(span.0, span.1),
                            ),
                        }
                    };
                    specs.push((edge, listed(spec)));
                    continue;
                }
                geom_brep::reask_pair(
                    [(keys[0], worn(0)), (keys[1], worn(1))],
                    &spec.carrier,
                    span,
                    crate::wedge_reach::wedge_reach_unfinished(
                        body,
                        sides,
                        &spec.carrier,
                        span,
                        site.band,
                    )
                    .bounds(),
                    declared,
                    site.band,
                )
                .map_err(|refusal| rim_seam_refusal(edge, refusal))?
            };
            specs.push((edge, listed(spec)));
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
    };
    let placed = place(body, &mut components, site, &mut cut)?;
    for component in &components {
        for (rim, &v) in component.rims.iter().zip(&component.sources) {
            cut.ring_edges.push((rim.twin, rim.edge));
            cut.ring_vertices.push((site.vertices[v], v));
        }
    }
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
