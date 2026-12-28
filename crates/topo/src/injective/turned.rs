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
//! vertex; two edges that leave it one way, within ε over their length, have
//! none. Nothing else is asked of it, and nothing is taken from where it
//! came from. In the turned chart the corner is read as in any chart, and
//! each thing the reading rests on is decided there:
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
//! **What the turn costs is in the enclosures.** The turned axes are
//! enclosed, of unit length to their enclosure, and every coordinate read
//! through them is an enclosure: no ε is granted for the turn.
//!
//! **What does not carry into the turned chart**, as into a sphere's pose
//! ([`super::posed_boundary`]):
//! - the readings the body made of the edges' ends in the stored chart
//!   ([`Rim::pair_chart`]), and the face's hulls there;
//! - the cell's boundary in reach. The turned rectangle holds the cell and
//!   more, so its ball and its local boundary are its own.

use geom_core::{Band, Interval, Real as _, Vec3};

use super::{
    Boundary, Cache, End, Local, Map, Piece, Presentation, Presented, Rim, Sheet, Stuck, Surface,
    Unpresented, Use, at, chart_ball, curved_walls, in_reach, mid, unit, vmid,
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

/// **The turn that reads the corner at `v`** (the module docs): in along one
/// of the two edges of `b` there and out along the other. `None` where there
/// are not two, or they leave `v` one way: their directions there part them by
/// no more than ε over the shorter of the two, at its speed at `v`. Such a pair
/// is a horn, whose sides no axis across them tells apart, and the difference of
/// its directions is their rounding. Taken for an axis, that rounding would keep
/// a corner stuck in every chart from being refused as one
/// (`a_horn_whose_depth_beside_the_vertex_is_past_eps_is_refused_as_untied`).
/// Nothing is certified by it.
fn turn(
    frame: &geom::Frame<Interval>,
    b: &Boundary,
    walls: &[usize],
    v: VertexKey,
    band: Band,
) -> Option<Turn> {
    // An edge's direction away from `v`, and its length at its speed there.
    let away = |r: &Rim| {
        let (carrier, span) = r.over()?;
        let end = End::of(r, v)?;
        let rate = vmid(carrier.deriv(end.pick(*span))) * end.away();
        Some((unit(rate)?, rate.norm() * (mid(span.1) - mid(span.0)).abs()))
    };
    let mut at_v = walls
        .iter()
        .filter_map(|&i| b.edges.get(i))
        .filter(|r| r.ends.contains(&v));
    let (Some(e), Some(f), None) = (at_v.next(), at_v.next(), at_v.next()) else {
        return None;
    };
    let ((e, e_long), (f, f_long)) = (away(e)?, away(f)?);
    let parted: Vec3<f64> = f - e;
    if parted.norm() * e_long.min(f_long) <= band.zero() {
        return None;
    }
    let through = unit(parted)?;
    Some(Turn::along(
        vmid(frame.u_ref()).dot(through),
        vmid(frame.v_ref()).dot(through),
    ))
}

/// `b` for a reading in the chart turned for the corner at `v`: the edges and
/// vertices as they are, and nothing read in the stored chart. Each edge's
/// image in the turned chart is kept with the edge
/// (`PlaneImage::turned_at`), so it is derived once for the corner.
fn unread_in_chart(b: &Boundary, v: VertexKey) -> Boundary {
    Boundary {
        sense: b.sense,
        edges: b
            .edges
            .iter()
            .map(|e| Rim {
                key: e.key,
                arc: e.arc.clone(),
                stated: e.stated.clone(),
                ends: e.ends,
                uses: e
                    .uses
                    .iter()
                    .map(|u| Use {
                        plus: u.plus,
                        image: None,
                        iso: None,
                        curve: None,
                    })
                    .collect(),
                pair_chart: Default::default(),
                plane_image: e.plane_image.turned_at(v),
            })
            .collect(),
        vertices: b.vertices.clone(),
        extent: None,
        unmet: None,
        loops: [None; 2],
        closes: false,
        corners: Vec::new(),
        walk: b.walk.clone(),
        facts: b.facts.clone(),
        // No line is lifted into this chart: each edge's image is derived in it,
        // and encloses one value.
        posed: false,
    }
}

/// A plane's frame; no other chart has a turn.
fn plane_frame(surface: &Surface<Interval>) -> Option<&geom::Frame<Interval>> {
    match surface {
        Surface::Plane { frame } => Some(frame),
        _ => None,
    }
}

/// **`piece`'s part of a plane face, read over a turned axis** (the module
/// docs), where its stored chart reads none of it, for `unread`: the cell holds
/// one vertex, and two of its `walls` end there.
///
/// Where the turned chart reads nothing either, the stored chart's answer
/// stands, unless it is that the part is stuck at a vertex. That says that no
/// cell holding the vertex is read, at any depth, and it is said of the stored
/// axes. It stands where the vertex has no turn, or the chart turned for it
/// says the same of it. Else a smaller cell may be read over the turned axis,
/// and this one is only not read here.
pub(super) fn present<'a>(
    piece: &Piece<'a>,
    walls: &[usize],
    near_edges: &[usize],
    near_vertices: &[VertexKey],
    unread: Unpresented,
    band: Band,
) -> Result<Presentation<'a>, Unpresented> {
    let turned = |v: VertexKey| {
        let turn = turn(plane_frame(piece.surface)?, piece.boundary, walls, v, band)?;
        Some(over(piece, (v, turn), near_edges, near_vertices, band))
    };
    let alone = match piece.local.vertices.as_slice() {
        [v] => turned(*v).map(|read| (*v, read)),
        _ => None,
    };
    let asked = match alone {
        Some((_, Ok(read))) => return Ok(read),
        Some((v, Err(unread))) => Some((v, unread)),
        None => None,
    };
    let Unpresented::Structural(Stuck::Vertices(vs)) = &unread else {
        return Err(unread);
    };
    let stuck_too = |v: VertexKey| match &asked {
        Some((at, unread)) if *at == v => stuck_at(unread, piece, v),
        _ => match turned(v) {
            Some(Err(unread)) => stuck_at(&unread, piece, v),
            Some(Ok(_)) => false,
            None => true,
        },
    };
    Err(if vs.iter().all(|&v| stuck_too(v)) {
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

/// [`present`], over the axis `turn` for the corner at `v`, whatever the axis.
fn over<'a>(
    piece: &Piece<'a>,
    (v, turn): (VertexKey, Turn),
    near_edges: &[usize],
    near_vertices: &[VertexKey],
    band: Band,
) -> Result<Presentation<'a>, Unpresented> {
    let not_here = Unpresented::Local(None);
    let Some(frame) = plane_frame(piece.surface) else {
        return Err(not_here);
    };
    let axis = frame.u_ref() * turn.c + frame.v_ref() * turn.s;
    let surface = Surface::Plane {
        frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            frame.origin(),
            frame.axis_unit(),
            axis,
        )),
    };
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
    let boundary = unread_in_chart(piece.boundary, v);
    let ball = chart_ball(&surface, x, y);
    let local = Local::of(&boundary, ball, band);
    let turned = Piece {
        toward: piece.toward,
        face: piece.face,
        surface: &surface,
        whole: false,
        boundary: &boundary,
        u: x,
        v: y,
        local: &local,
        ball,
    };
    let walls = in_reach(&turned);
    let read = curved_walls(
        &turned,
        &walls,
        [Sheet::Free; 2],
        near_edges,
        near_vertices,
        band,
    );
    let mut parts = read
        .unwrap_or(Err(not_here.clone()))?
        .into_pieces()
        .into_iter()
        .map(|p| stored(p, piece.surface, turn));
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
