//! **A plane face's corner read over a turned axis**, where neither axis of
//! its chart reads it.
//!
//! A corner whose edges run on into one another is read as one run of the
//! two, a graph over one of the chart's axes ([`super::graph_read`]). An edge
//! along one axis is no graph over the other, so a corner of two edges, each
//! along an axis of its own, is a graph over neither. That is a fact of the
//! axes and not of the corner.
//!
//! **A plane's chart may be turned at will.** The same plane with its frame
//! turned about its normal is another chart of it, by a rotation of the
//! coordinates. So the face is read again in the turned chart, by the same
//! readers and with the same refusals, and what comes back is mapped onto the
//! stored chart: `(x, y) ↦ x·a + y·b`, `a` and `b` the turned axes in it. A
//! curved chart has no such turn, and is not read here.
//!
//! **Which axis is only where to look.** It is the way in along one edge and
//! out along the other, read off the middles of their directions at the
//! vertex, and nothing is taken from where it came from. In the turned chart
//! the corner is read as in any chart, and each thing the reading rests on is
//! decided there:
//! - the vertex: both edges' ends at it, placed in the turned chart and held
//!   to one another within the vertex's own concession ([`super::on_vertex`]);
//! - the two edges as one graph: each one's rate along the axis of one sign
//!   over all of it in the rectangle ([`super::monotone_run`],
//!   [`super::line_onward`]);
//! - the face's side of that graph: by the way the shared edge is walked and
//!   the sign it advances with ([`super::graph_read`]);
//! - nothing else in the rectangle: every other edge and vertex in its reach
//!   ([`super::beside_of`]).
//!
//! So an axis over which the corner reads is a sound one, and one that is
//! badly chosen reads nothing.
//!
//! **A corner may have no turn**, and then its chart's answer stands
//! ([`Turned::of`]). The two edges are one graph over the axis only if one
//! advances along it into the vertex and the other out of it. An edge's
//! advance is read piece by piece, and its pieces are the edge's own
//! ([`super::PIECES`] to a span), whatever the cell. So where the piece at the
//! vertex turns back along the axis, or is not told, it is so in every cell that
//! holds the vertex. Two edges that leave the vertex a hair apart are such a
//! corner, by how much they bend over one piece, and a horn's two at any bend.
//!
//! **What the turn costs is in the enclosures.** The turned axes are
//! enclosed, of unit length to their enclosure, and every coordinate read
//! through them is an enclosure: no ε is granted for the turn.
//!
//! **What does not carry into the turned chart** is what
//! [`super::in_another_chart`] leaves out, and the cell's boundary in reach:
//! the turned rectangle holds the cell and more, so its ball and its local
//! boundary are its own.

use geom_core::{Band, Interval, Real as _, Sign, Vec3};

use super::{
    Axis, Boundary, Cache, End, Local, Map, Piece, Pieces, Presentation, Presented, Sheet, Stuck,
    Surface, Unpresented, Use, at, certified_hi, certified_lo, chart_ball, column_advance,
    corner_of, corner_read, curved_wall, curved_walls, form_of, in_another_chart, in_reach,
    near_at, through_of, unit, vmid,
};
use crate::entity::VertexKey;

/// **The turn**: the turned chart's first axis in the stored one, `(c, s)`,
/// its second `(−s, c)`.
#[derive(Clone, Copy, Debug)]
struct Turn {
    c: Interval,
    s: Interval,
}

impl Turn {
    /// The turn whose first axis is along `(x, y)`, nonzero.
    fn along(x: f64, y: f64) -> Self {
        let k = at(1.0) / (at(x).powi(2) + at(y).powi(2)).sqrt();
        Self {
            c: at(x) * k,
            s: at(y) * k,
        }
    }

    /// A stored chart's point or direction, in the turned one.
    fn onto(self, [u, v]: [Interval; 2]) -> [Interval; 2] {
        [u * self.c + v * self.s, v * self.c - u * self.s]
    }

    /// A turned chart's point or direction, in the stored one.
    fn back(self, [x, y]: [Interval; 2]) -> [Interval; 2] {
        [x * self.c - y * self.s, x * self.s + y * self.c]
    }
}

/// A plane's frame; no other chart has a turn.
fn plane_frame(surface: &Surface<Interval>) -> Option<&geom::Frame<Interval>> {
    match surface {
        Surface::Plane { frame } => Some(frame),
        _ => None,
    }
}

/// What of the face's boundary the pair shares: its edges and vertices near
/// the partner.
#[derive(Clone, Copy, Debug)]
struct Shares<'s> {
    edges: &'s [usize],
    vertices: &'s [VertexKey],
}

/// **A plane face in the chart turned by `turn`**: that chart, the turn, and
/// the face's boundary with nothing read in it yet.
struct Turned {
    turn: Turn,
    surface: Surface<Interval>,
    boundary: Boundary,
}

impl Turned {
    /// The face bounded by `b` on the plane of `frame`, its chart turned by
    /// `turn`, whatever the turn.
    fn by(frame: &geom::Frame<Interval>, b: &Boundary, turn: Turn) -> Self {
        let axis = frame.u_ref() * turn.c + frame.v_ref() * turn.s;
        Self {
            turn,
            surface: Surface::Plane {
                frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                    frame.origin(),
                    frame.axis_unit(),
                    axis,
                )),
            },
            // A plane's uses hold no reading. Nor is the boundary a pose's
            // ([`Boundary::posed`]), of lines lifted from another chart: that is
            // read of a use's coordinate line, and a plane's use has none.
            boundary: in_another_chart(b, |_, u| Use {
                plus: u.plus,
                image: None,
                iso: None,
                curve: None,
            }),
        }
    }

    /// **The chart turned for the corner at `v`** (the module docs), of the two
    /// of `walls` that end there: in along one of them and out along the other.
    /// `None` where there are not two, or no cell holding `v` reads them as one
    /// graph over that axis: their pieces at `v` do not advance along it opposite
    /// ways ([`Self::leaves`]), or no corner reading reads what the pair shares of
    /// them ([`corner_read`]).
    fn of(
        frame: &geom::Frame<Interval>,
        b: &Boundary,
        walls: &[usize],
        v: VertexKey,
        shares: Shares<'_>,
        band: Band,
    ) -> Option<Self> {
        let at_v: Vec<usize> = walls
            .iter()
            .copied()
            .filter(|&i| b.edges.get(i).is_some_and(|r| r.ends.contains(&v)))
            .collect();
        let &[e, f] = at_v.as_slice() else {
            return None;
        };
        // An edge's direction away from `v`.
        let away = |i: usize| {
            let r = b.edges.get(i)?;
            let (carrier, span) = r.over()?;
            let end = End::of(r, v)?;
            unit(vmid(carrier.deriv(end.pick(*span))) * end.away())
        };
        let parted: Vec3<f64> = away(f)? - away(e)?;
        let through = unit(parted)?;
        let turned = Self::by(
            frame,
            b,
            Turn::along(
                vmid(frame.u_ref()).dot(through),
                vmid(frame.v_ref()).dot(through),
            ),
        );
        let [e, f] = turned.leaves([e, f], v, shares, band)?;
        let Shares { edges, vertices } = shares;
        let shared = vertices.contains(&v) || at_v.iter().any(|i| edges.contains(i));
        let read = || {
            let (s, b) = (&turned.surface, &turned.boundary);
            corner_read(s, b, false, &at_v, edges, vertices, v, band)
        };
        (e != f && (!shared || read())).then_some(turned)
    }

    /// **Which way along the turned axis each of the edges `at_v` leaves `v`**,
    /// by its pieces that hold `v`, cut as the corner's reading cuts them: the
    /// curve it reads as [`through_of`] continues it past the vertex, the next
    /// edge over its own span. `None` where the edges make no corner
    /// ([`corner_of`]), or a piece's advance is not of one sign.
    fn leaves(
        &self,
        at_v: [usize; 2],
        v: VertexKey,
        shares: Shares<'_>,
        band: Band,
    ) -> Option<[Sign; 2]> {
        let (b, surface) = (&self.boundary, &self.surface);
        let axis = plane_frame(surface)?.u_ref();
        let (near_edges, near_v) = near_at(b, shares.edges, shares.vertices, &v);
        let corner = corner_of(b, &at_v, &near_edges, near_v, &[v])?;
        let curved = |i: usize| curved_wall(surface, b, i);
        // Read from a line, the run is still the curve's ([`super::run_from_line`]).
        let read = if curved(corner.read) {
            corner.read
        } else {
            corner.other
        };
        let leaves = |i: usize| {
            let r = b.edges.get(i)?;
            let (carrier, (t0, t1)) = r.over()?;
            let end = End::of(r, v)?;
            let along = if curved(i) {
                let form = form_of(surface, r, band)?;
                let chart = form.chart();
                let own = (certified_lo(*t0), certified_hi(*t1));
                let span = if i == read {
                    through_of(b, r, Some(corner), own, !chart.extends_past_span())
                        .ok()??
                        .span
                } else {
                    own
                };
                let t = end.pick(own);
                let pieces = Pieces::of(chart, Axis::U, span, false);
                let holds = |p: &Interval| certified_lo(*p) <= t && t <= certified_hi(*p);
                let mut at_t = (0..pieces.t.len())
                    .filter(|&k| holds(&pieces.t[k]))
                    .map(|k| pieces.advance(&((0, k), 0)));
                let first = at_t.next()??;
                at_t.all(|s| s == Some(first)).then_some(first)?
            } else {
                column_advance(carrier.deriv(end.pick((*t0, *t1))).dot(axis))?
            };
            Some(end.pick((along, along.flip())))
        };
        let [e, f] = at_v.map(leaves);
        Some([e?, f?])
    }
}

/// **`piece`'s part of a plane face, read over a turned axis** (the module
/// docs), where its stored chart reads none of it, for `unread`. It is read
/// where the cell holds one vertex and two of its `walls` end there.
///
/// Where the turned chart reads nothing either, the stored chart's answer
/// stands, unless it is that the part is stuck at vertices of the cell. That
/// says that no cell holding one of them is read, at any depth, and it is said
/// of the stored axes. It stands where every one of them is stuck over its
/// turned axis too: it has no turn ([`Turned::of`]), or the chart turned for it
/// says so. Else a smaller cell may be read there, and this one is `Local`. So a
/// cell stuck at two vertices, one of them read over a turned axis, is `Local`
/// whole; the smaller cell that holds the other alone says again that it is
/// stuck.
pub(super) fn present<'a>(
    piece: &Piece<'a>,
    walls: &[usize],
    near_edges: &[usize],
    near_vertices: &[VertexKey],
    unread: Unpresented,
    band: Band,
) -> Result<Presentation<'a>, Unpresented> {
    let Some(frame) = plane_frame(piece.surface) else {
        return Err(unread);
    };
    let shares = Shares {
        edges: near_edges,
        vertices: near_vertices,
    };
    let turned = |v: VertexKey| Turned::of(frame, piece.boundary, walls, v, shares, band);
    // A cell of several vertices is not read, only asked whether a smaller one
    // may be: by the turn, and with no reading made of it.
    let alone = match piece.local.vertices.as_slice() {
        [v] => Some((*v, turned(*v).map(|t| over(piece, &t, shares, band)))),
        _ => None,
    };
    let asked = match alone {
        Some((_, Some(Ok(read)))) => return Ok(read),
        Some((v, Some(Err(unread)))) => Some((v, stuck_at(&unread, piece, v))),
        Some((v, None)) => Some((v, true)),
        None => None,
    };
    let Unpresented::Structural(Stuck::Vertices(vs)) = &unread else {
        return Err(unread);
    };
    let stuck_too = |v: &VertexKey| match asked {
        Some((at, stuck)) if at == *v => stuck,
        _ => turned(*v).is_none(),
    };
    Err(if vs.iter().all(stuck_too) {
        unread
    } else {
        Unpresented::Local(None)
    })
}

/// Whether `unread`, of `piece`'s part, says that no cell holding `v` is read,
/// at any depth.
fn stuck_at(unread: &Unpresented, piece: &Piece<'_>, v: VertexKey) -> bool {
    match unread {
        Unpresented::Structural(stuck) => stuck.vertices(piece).contains(&v),
        Unpresented::Local(_) | Unpresented::Collapsed(_) => false,
    }
}

/// `piece`'s part of the face, read in the chart `turned`, whatever the turn.
fn over<'a>(
    piece: &Piece<'a>,
    turned: &Turned,
    shares: Shares<'_>,
    band: Band,
) -> Result<Presentation<'a>, Unpresented> {
    let not_here = Unpresented::Local(None);
    let Turned {
        turn,
        surface,
        boundary,
    } = turned;
    // The turned rectangle about the cell: the hull of its corners.
    let corners = [
        (piece.u.0, piece.v.0),
        (piece.u.0, piece.v.1),
        (piece.u.1, piece.v.0),
        (piece.u.1, piece.v.1),
    ]
    .map(|(u, v)| turn.onto([at(u), at(v)]));
    let [x, y] = super::reach_of(corners.into_iter());
    if ![x.0, x.1, y.0, y.1].iter().all(|x| x.is_finite()) {
        return Err(not_here);
    }
    let ball = chart_ball(surface, x, y);
    let local = Local::of(boundary, ball, band);
    let rect = Piece {
        toward: piece.toward,
        face: piece.face,
        surface,
        whole: false,
        boundary,
        u: x,
        v: y,
        local: &local,
        ball,
    };
    // The rectangle's walls, and not the cell's. Were one left out,
    // [`super::beside_of`] would still refuse it, from `local`.
    let walls = in_reach(&rect);
    let read = curved_walls(
        &rect,
        &walls,
        [Sheet::Free; 2],
        shares.edges,
        shares.vertices,
        band,
    );
    let mut parts = read
        .unwrap_or(Err(not_here.clone()))?
        .into_pieces()
        .into_iter()
        .map(|p| stored(p, piece.surface, *turn));
    match (parts.next(), parts.next(), parts.next()) {
        (Some(p), None, _) => Ok(Presentation::Of(Box::new(p))),
        (Some(p), Some(q), None) => Ok(Presentation::Pair(Box::new(p), Box::new(q))),
        _ => Err(not_here),
    }
}

/// `p`, presented in the turned chart, on `surface`'s stored one.
fn stored<'a>(p: Presented<'_>, surface: &'a Surface<Interval>, turn: Turn) -> Presented<'a> {
    let (zero, one) = (at(0.0), at(1.0));
    let (o, a, b) = match p.map {
        Map::Chart => ([zero; 2], [one, zero], [zero, one]),
        Map::Affine { o, a, b } => (o, a, b),
    };
    Presented {
        surface,
        map: Map::Affine {
            o: turn.back(o),
            a: turn.back(a),
            b: turn.back(b),
        },
        x: p.x,
        y: p.y,
        zero: p.zero,
        corner: p.corner,
        cache: Cache::default(),
        // Spelled in the turned chart.
        origin: None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod rows;
