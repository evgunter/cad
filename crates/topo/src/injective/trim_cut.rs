//! **How a face's boundary cuts a small rectangle of its chart** ([`trim_cut`]):
//! what says that two stations of a trimmed face are neighbours on it.

use super::{Axis, Boundary, ChartRect, Use, certified_hi, certified_lo, hull, iv};
use geom_core::{Interval, Point2};

/// How a face's boundary cuts a rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TrimCut {
    /// No image of an edge meets it: it lies in the face, or off it.
    Clear,
    /// One arc cuts it, grown to the rectangle named, which holds the one
    /// asked of.
    Once(ChartRect),
}

/// One use's image, by the box that holds it.
struct Image {
    at: [Interval; 2],
    /// It meets every rectangle in one piece.
    in_one_piece: bool,
    ends: [(crate::VertexKey, Point2<Interval>); 2],
}

/// **How the face with `boundary` is cut by it in the rectangle `rect` of its
/// chart**, the part of the face in the rectangle being one connected piece
/// wherever this answers. `window` is what the chart is read over.
///
/// **Why.** An image that moves one way or not at all in each channel meets a
/// rectangle in one piece: the parameters at which it is in the rectangle's
/// `u`-range are an interval, those at which it is in its `v`-range another,
/// and the two meet in one. So one such image, or two that end at one vertex
/// inside the rectangle, is one simple arc there. An arc parts a rectangle in
/// two at most, the face lies on one side of it, and that side is one piece.
///
/// **It speaks of the chart alone.** An edge that passes near in space, on
/// another sheet of the carrier or on this one the long way round, is not in
/// the rectangle and has no say.
///
/// `None`, which says nothing:
/// - an image that may turn back on itself in the rectangle: a hairpin edge
///   may enter it twice, and the face between its two legs is then a piece of
///   its own;
/// - two images with no common vertex in the rectangle, the two sides of a
///   slit, and three images or more;
/// - an edge with no image, and an image that leaves the window: on a chart
///   that closes, a turn back it may lie in the rectangle.
pub(crate) fn trim_cut(boundary: &Boundary, window: ChartRect, rect: ChartRect) -> Option<TrimCut> {
    let mut images = Vec::new();
    for rim in &boundary.edges {
        rim.arc.as_ref()?;
        for us in &rim.uses {
            let [p, q] = us.image?;
            let (at, in_one_piece) = held(us, [p, q])?;
            if !(within(at[0], window.0) && within(at[1], window.1)) {
                return None;
            }
            images.push(Image {
                at,
                in_one_piece,
                ends: [(rim.ends[0], p), (rim.ends[1], q)],
            });
        }
    }
    // A vertex on the rectangle's side is taken in, its rounding with it.
    let mut grown = [iv(rect.0), iv(rect.1)];
    for (_, p) in images.iter().flat_map(|i| i.ends) {
        if meets(p.x, grown[0]) && meets(p.y, grown[1]) {
            grown = [hull(grown[0], p.x), hull(grown[1], p.y)];
        }
    }
    let [u, v] = grown;
    let (u, v) = (
        (certified_lo(u), certified_hi(u)),
        (certified_lo(v), certified_hi(v)),
    );
    let near: Vec<&Image> = (images.iter())
        .filter(|i| meets(i.at[0], grown[0]) && meets(i.at[1], grown[1]))
        .collect();
    let inside = |p: Point2<Interval>| within(p.x, u) && within(p.y, v);
    match near.as_slice() {
        [] => Some(TrimCut::Clear),
        [one] => one.in_one_piece.then_some(TrimCut::Once((u, v))),
        [a, b] => {
            let joined = a.ends.iter().any(|&(key, p)| {
                (b.ends.iter()).any(|&(other, q)| key == other && inside(p) && inside(q))
            });
            (a.in_one_piece && b.in_one_piece && joined).then_some(TrimCut::Once((u, v)))
        }
        _ => None,
    }
}

/// The box that holds `us`'s image, with its ends at `ends`, and whether the
/// image moves one way or not at all in each channel.
fn held(us: &Use, [p, q]: [Point2<Interval>; 2]) -> Option<([Interval; 2], bool)> {
    let ends = [hull(p.x, q.x), hull(p.y, q.y)];
    if let Some(iso) = us.iso {
        let mut at = ends;
        at[iso.held.index()] = hull(at[iso.held.index()], iso.at);
        return (!iso.full).then_some((at, true));
    }
    let curve = us.curve.as_ref()?;
    let span = iv(curve.span());
    let [u, v] = curve.raw(span)?;
    let one_way = [Axis::U, Axis::V].into_iter().all(|axis| {
        let rate = curve.rate(axis, span);
        certified_lo(rate) > 0.0 || certified_hi(rate) < 0.0
    });
    Some(([hull(ends[0], u), hull(ends[1], v)], one_way))
}

fn meets(a: Interval, b: Interval) -> bool {
    certified_lo(a) <= certified_hi(b) && certified_lo(b) <= certified_hi(a)
}

fn within(a: Interval, (lo, hi): (f64, f64)) -> bool {
    lo <= certified_lo(a) && certified_hi(a) <= hi
}
