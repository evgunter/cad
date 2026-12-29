//! **Two strips of one chain that run away from each other.**
//!
//! Predicate 2's screen holds two requested edges of a face to the distance
//! between them, less both setbacks, whichever way the two strips run
//! (`battery::consumption_sweep`). Two links joined by a run that turns less
//! than a half turn it does not ask about (`battery::chain_apart`). At a half
//! turn that argument ends, and a half turn is the ordinary case: the two
//! sides of a slot, the two long arcs of a curved one. There what parts the
//! strips is the way they run. Over the block round a slot's mouth they run
//! away from each other, and no size brings them together; over the slot's
//! own floor they run toward each other, and the distance is the question.
//!
//! # The reading
//!
//! A strip lies on one side of its own edge's line or circle, the side its
//! trimline is on. So where the whole of one strip lies certainly on the
//! other side of the other's edge, they share no point. Each side is read as
//! a level ([`Level`]), nought on the edge and more within the strip, and the
//! other strip by the highest level it reaches ([`highest`]), its ends
//! included. Each answer but a certain one leaves the pair to the screen.
//!
//! Two arcs that face each other across open room meet at some size, and that
//! size has a closed form, which the screen takes with its samples
//! ([`round_ends_gap`]).

use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Bounds, Decide, Point3, Real, Vec3};
use topo::{Body, EdgeKey, FaceKey, VertexKey};

use super::BlendError;
use super::arms::{ArmRecord, TrimShape};

use super::chain::{Chain, ChainClosure, Link};
use super::surgery::{facing_gap, piece_along, piece_distance, stored_piece, strip_frame};

/// How far a point of a flat face stands past a strip's edge, on the
/// strip's side of it.
enum Level<T: Real> {
    /// From the line through `on`, along the unit `into`.
    Line { on: Point3<T>, into: Vec3<T> },
    /// From the circle of `radius` about `centre`, outward or inward.
    Circle {
        centre: Point3<T>,
        radius: T,
        outward: bool,
    },
}

/// A strip on a flat face: its edge's level, its width, and its trimline's
/// radius where it goes round.
struct Strip<T: Real> {
    level: Level<T>,
    wide: T,
    trim: Option<T>,
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only to select which pairs the screen asks about, each uncertain read leaving the pair to it
fn strip<T: Decide + Bounds>(
    body: &Body<T>,
    l: &Link<T, ArmRecord<T>>,
    face: FaceKey,
) -> Result<Option<Strip<T>>, BlendError> {
    let Some(trim) = l.trim_record(face) else {
        return Ok(None);
    };
    Ok(match trim.curve {
        TrimShape::Line(_) if l.arm.is_plane_plane() => {
            let (o, into, wide) = strip_frame(body, l, face)?;
            Some(Strip {
                level: Level::Line {
                    on: o - into * wide,
                    into,
                },
                wide,
                trim: None,
            })
        }
        TrimShape::Circle { frame, radius: at } if l.arm.is_coaxial() => {
            let (carrier, _) = stored_piece(body, l.edge())?;
            let Some(radius) = carrier.as_circle().map(geom::Circle::radius) else {
                return Ok(None);
            };
            let outward = certified_lo(at - radius) > 0.0;
            if !(outward || certified_hi(at - radius) < 0.0) {
                return Ok(None);
            }
            Some(Strip {
                level: Level::Circle {
                    centre: frame.origin(),
                    radius,
                    outward,
                },
                wide: (at - radius).abs(),
                trim: Some(at),
            })
        }
        _ => None,
    })
}

/// **The highest `level` that the strip of `l` reaches**, or more; `None`
/// where nothing here reads it.
///
/// Where the chain runs on tangent, the strip ends square to its edge. Where
/// the chain ends at a corner ([`ends_past`]) it may reach further, and only
/// a straight strip against a line is read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only to select which pairs the screen asks about, each uncertain read leaving the pair to it
fn highest<T: Decide + Bounds>(
    body: &Body<T>,
    level: &Level<T>,
    (l, of): (&Link<T, ArmRecord<T>>, &Strip<T>),
    ends: &[(VertexKey, Option<Beyond<T>>)],
) -> Result<Option<T>, BlendError> {
    let (carrier, window) = stored_piece(body, l.edge())?;
    let (from, to) = (carrier.eval(window.0), carrier.eval(window.1));
    Ok(match (level, &of.level) {
        (&Level::Line { on, into }, &Level::Line { into: wide_way, .. }) => {
            let along = |p: Point3<T>| (p - on).dot(into);
            let far = wide_way * of.wide;
            let mut top = along(from)
                .max(along(to))
                .max(along(from + far))
                .max(along(to + far));
            for &(v, beyond) in ends {
                let Some(beyond) = beyond else {
                    return Ok(None);
                };
                let way = (to - from).normalize();
                let out = if l.end() == v { way } else { -way };
                match beyond {
                    // The trimline ends on the edge that the face goes on
                    // along.
                    Beyond::Cut(edge) => {
                        let (carrier, window) = stored_piece(body, edge)?;
                        let Some((_, high)) = piece_along(carrier, window, on, into) else {
                            return Ok(None);
                        };
                        top = top.max(high);
                    }
                    // The two trimlines cross within both widths over the
                    // sine of the angle between the edges.
                    Beyond::Met(edge, wide) => {
                        let (next, span) = stored_piece(body, edge)?;
                        if !matches!(next, geom::Curve3::Line(_)) {
                            return Ok(None);
                        }
                        let sine = way
                            .cross((next.eval(span.1) - next.eval(span.0)).normalize())
                            .norm();
                        if certified_lo(sine) <= 0.0 {
                            return Ok(None);
                        }
                        let past = (of.wide + wide) / sine;
                        top = top + (out.dot(into) * past).max(T::zero());
                    }
                }
            }
            Some(top)
        }
        _ if !ends.is_empty() => None,
        // An arc's trimline is its own arc, larger or smaller about its
        // centre, and so is what either reaches along a direction.
        (&Level::Line { on, into }, &Level::Circle { centre, radius, .. }) => {
            let Some((_, high)) = piece_along(carrier, window, centre, into) else {
                return Ok(None);
            };
            let Some(at) = of.trim else { return Ok(None) };
            Some((centre - on).dot(into) + high.max(high * (at / radius)))
        }
        (
            &Level::Circle {
                centre,
                radius,
                outward,
            },
            other,
        ) => {
            let (near, far) = match (other, of.trim) {
                (
                    &Level::Circle {
                        centre: c, radius, ..
                    },
                    Some(at),
                ) => {
                    let off = (c - centre).norm();
                    (radius.min(at) - off, off + radius.max(at))
                }
                (&Level::Line { into, .. }, _) => {
                    let Some((near, far)) = piece_distance(carrier, window, centre) else {
                        return Ok(None);
                    };
                    let past = into * of.wide;
                    let corner = |p: Point3<T>| (p + past - centre).norm();
                    (near - of.wide, far.max(corner(from)).max(corner(to)))
                }
                (Level::Circle { .. }, None) => return Ok(None),
            };
            Some(if outward { far - radius } else { radius - near })
        }
    })
}

/// How a strip ends where its chain does, at a corner of the face: on the
/// edge the face goes on along, or where it meets the strip of that edge, so
/// wide.
#[derive(Clone, Copy)]
enum Beyond<T> {
    Cut(EdgeKey),
    Met(EdgeKey, T),
}

/// A face's edges, and how wide a strip the request takes off the face along
/// one, `None` where it does not ask for that edge.
pub(super) type Boundary<'a, T> = (&'a [EdgeKey], &'a dyn Fn(EdgeKey) -> Option<T>);

/// The ends of `l` that its chain ends at, each with how the strip ends
/// there on the face whose boundary edges are `boundary`; `None` where not
/// one edge goes on.
fn ends_past<T: Real>(
    body: &Body<T>,
    chain: &Chain<T, ArmRecord<T>>,
    l: &Link<T, ArmRecord<T>>,
    (boundary, wide): Boundary<'_, T>,
) -> Vec<(VertexKey, Option<Beyond<T>>)> {
    let ChainClosure::Open { head, tail } = chain.closure else {
        return Vec::new();
    };
    [l.start(), l.end()]
        .into_iter()
        .filter(|v| *v == head || *v == tail)
        .map(|v| {
            let mut on = boundary.iter().copied().filter(|&e| {
                e != l.edge() && body.edge_vertices(e).is_some_and(|(a, b)| a == v || b == v)
            });
            let beyond = match (on.next(), on.next()) {
                (Some(e), None) => Some(wide(e).map_or(Beyond::Cut(e), |w| Beyond::Met(e, w))),
                _ => None,
            };
            (v, beyond)
        })
        .collect()
}

/// **Whether the strips of two links of `chain` on the flat `face` certainly
/// share no point** (module docs): one of them lies wholly on the far side of
/// the other's edge.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only to select which pairs the screen asks about, each uncertain read leaving the pair to it
pub(super) fn run_apart<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    chain: &Chain<T, ArmRecord<T>>,
    pair: [&Link<T, ArmRecord<T>>; 2],
    boundary: Boundary<'_, T>,
) -> Result<bool, BlendError> {
    if !matches!(body.face_surface(face), Ok(geom::Surface::Plane { .. })) {
        return Ok(false);
    }
    let [a, b] = pair;
    let (Some(sa), Some(sb)) = (strip(body, a, face)?, strip(body, b, face)?) else {
        return Ok(false);
    };
    for (level, l, of) in [(&sa.level, b, &sb), (&sb.level, a, &sa)] {
        let ends = ends_past(body, chain, l, boundary);
        if let Some(top) = highest(body, level, (l, of), &ends)?
            && certified_hi(top) < 0.0
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// **How far apart two arcs' edges stand on the flat `face` where they face
/// each other across it**, each strip on the outside of its arc: the round ends
/// of a curved slot that comes back on itself, or two round bosses side by side
/// ([`facing_gap`]). The screen's own samples of the two edges stand a little
/// further apart than this, and so let through two strips that just meet.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only to select which pairs have a closed form, the others left to the samples
pub(super) fn round_ends_gap<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    [a, b]: [&Link<T, ArmRecord<T>>; 2],
) -> Result<Option<T>, BlendError> {
    if !matches!(body.face_surface(face), Ok(geom::Surface::Plane { .. })) {
        return Ok(None);
    }
    let centre = |l| {
        strip(body, l, face).map(|s| match s?.level {
            Level::Circle {
                centre,
                outward: true,
                ..
            } => Some(centre),
            _ => None,
        })
    };
    let (Some(ca), Some(cb)) = (centre(a)?, centre(b)?) else {
        return Ok(None);
    };
    let ((ka, wa), (kb, wb)) = (stored_piece(body, a.edge())?, stored_piece(body, b.edge())?);
    Ok(facing_gap((ka, wa, ca), (kb, wb, cb)))
}

/// **The end of a chain whose foot leaves the flat `face`'s boundary**:
/// the edge that the face goes on along there,
/// which the request leaves out, runs away from the strip, so the trimline
/// meets that edge's line past its end, over the open face. No size builds
/// such an end, so where the clearance screen refuses an edge of the
/// chain it is what the refusal says ([`UnbuiltEnd::FootInsideAFace`]).
/// `None` where nothing here reads one (a round side's end most often stops at
/// how its end face stands, which is another refusal), or where another chain
/// ends there too.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only to choose which of two refusals a request gets
pub(super) fn foot_off_the_face<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    chains: &[Chain<T, ArmRecord<T>>],
    of: usize,
    boundary: Boundary<'_, T>,
) -> Result<Option<VertexKey>, BlendError> {
    let chain = &chains[of];
    let ended = |v: VertexKey| {
        chains.iter().enumerate().any(|(k, c)| {
            let ends =
                matches!(c.closure, ChainClosure::Open { head, tail } if head == v || tail == v);
            k != of && ends
        })
    };
    for l in chain.links() {
        for (v, beyond) in ends_past(body, chain, l, boundary) {
            let (Some(Beyond::Cut(edge)), false) = (beyond, ended(v)) else {
                continue;
            };
            let Some(Strip {
                level: Level::Line { into, .. },
                ..
            }) = strip(body, l, face)?
            else {
                continue;
            };
            let cap = topo::edge_faces(body, edge)
                .into_iter()
                .find(|&f| f != face);
            let flat = |f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. }));
            let (next, span) = stored_piece(body, edge)?;
            if !(cap.is_some_and(flat) && matches!(next, geom::Curve3::Line(_))) {
                continue;
            }
            let run = next.eval(span.1) - next.eval(span.0);
            let away = if body.edge_vertices(edge).is_some_and(|(a, _)| a == v) {
                run
            } else {
                -run
            };
            if certified_hi(away.normalize().dot(into)) < 0.0 {
                return Ok(Some(v));
            }
        }
    }
    Ok(None)
}
