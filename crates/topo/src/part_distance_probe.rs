//! **Measurement only: a prototype of the boundary part's distance to the
//! other face as trimmed** (`[topology.tiers]` on `embed/ev-near-locus`:
//! "read on the part's own pieces: bounded from below over that face's
//! surface less what is decided outside its trim, and from above by
//! points decided on the face"). Never called by the kernel.
//!
//! Best-first branch and bound over pairs (a piece of the part, an
//! element of the face):
//! - a piece of the part is a parameter interval of its carrier, enclosed
//!   by the carrier at the interval (a spline by its restricted net); a
//!   vertex part is its point. These are this probe's own bisection, not
//!   the walk's cells nor the cover's pieces: a part is no cell of the
//!   walk, and its cover's pieces are fixed in count;
//! - an element of the face is a cell of its window (`window_of`'s chart
//!   rectangle, `rect_enclosure`), placed against the trim by
//!   `cell_region_lifted` (a cell DECIDED `Outside` is dropped; `Inside`
//!   and `Undecided` are kept), or a piece of one of its boundary arcs
//!   (`lift_boundary`), which gives points on the face only.
//!
//! **Bound from below** (certified at `Interval`): `separation` of the two
//! enclosures, its `lo`, over the cells kept. A pair whose bound passes the
//! band's top (`Band::escalate`, 10ε) is cleared and dropped.
//! **Bound from above** (certified at `Interval`): `separation`'s `hi`
//! between a point of the part (a piece's middle, evaluated at the
//! interval point) and a point decided on the face: on a cell decided
//! `Inside`, the cell's point nearest the part's (a plane's affine chart
//! clamped to the cell) or its centre (any other carrier); on a boundary
//! arc, its piece's middle. A bound from above at or under the band's top
//! refuses, with that pair as its exhibit.
//!
//! The comparisons with the band's top are raw `f64` compares of the
//! certified ends: a prototype, not the funnel.
#![allow(missing_docs)]
use std::cmp::Ordering;
use std::collections::BinaryHeap;

use geom::Curve3;
use geom_core::interval::Interval;
use geom_core::{Band, Bounds, CertifiedBounds, Decide, Point3, Real as _};

fn mid(x: Interval) -> f64 {
    0.5 * (x.lo() + x.hi())
}

use super::{Which, separation, window_of};
use crate::Body;
use crate::cell_region::{BoundaryStop, CellRegion, cell_region_lifted, lift_boundary};
use crate::entity::{EdgeKey, FaceKey, VertexKey};

/// A boundary part: an edge or a vertex.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    Edge(EdgeKey),
    Vertex(VertexKey),
    /// A segment given by its ends, no part of the body: for reading the
    /// reader at a set distance.
    Segment([f64; 3], [f64; 3]),
}

/// What the reading reached.
#[derive(Clone, Debug)]
pub struct Reading {
    /// `Clears`, `Refuses` (a point of the face within the band's top),
    /// or `Floor` (the depth floor or the pair cap reached first).
    pub verdict: &'static str,
    /// The least bound from below over the pairs left or cleared, metres
    /// (certified at `Interval`, its `lo`).
    pub lower: f64,
    /// The least bound from above found, metres (certified, its `hi`).
    pub upper: f64,
    /// The exhibit of the least bound from above: the part's point, the
    /// face's point, and what the face's point is (`Inside` cell, cell
    /// nearest point, boundary arc).
    pub exhibit: Option<([f64; 3], [f64; 3], &'static str)>,
    /// The deepest halving reached on the part's side and on the face's.
    pub depth_part: u32,
    pub depth_face: u32,
    /// Pairs read, and cells placed by kind.
    pub pairs: usize,
    pub inside: usize,
    pub outside: usize,
    pub undecided: usize,
    pub seconds: f64,
}

#[derive(Clone, Copy, Debug)]
enum Elem {
    Cell { u: (f64, f64), v: (f64, f64), depth: u32 },
    Arc { i: usize, t: (f64, f64), depth: u32 },
}

#[derive(Clone, Copy, Debug)]
struct Item {
    lower: f64,
    piece: (f64, f64),
    piece_depth: u32,
    elem: Elem,
}

impl PartialEq for Item {
    fn eq(&self, o: &Self) -> bool {
        self.lower.total_cmp(&o.lower) == Ordering::Equal
    }
}
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    // Least bound first.
    fn cmp(&self, o: &Self) -> Ordering {
        o.lower.total_cmp(&self.lower)
    }
}

fn f3(p: Point3<Interval>) -> [f64; 3] {
    [mid(p.x), mid(p.y), mid(p.z)]
}

fn diam(p: Point3<Interval>) -> f64 {
    let w = |x: Interval| x.hi() - x.lo();
    (w(p.x).powi(2) + w(p.y).powi(2) + w(p.z).powi(2)).sqrt()
}

fn arc_box(c: &Curve3<Interval>, t: (f64, f64)) -> Point3<Interval> {
    match c {
        Curve3::Nurbs(n) => n.span_enclosure(t.0, t.1).unwrap_or_else(|| {
            let w = Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY);
            Point3::new(w, w, w)
        }),
        _ => c.eval(Interval::from_bounds(t.0, t.1)),
    }
}

fn halves((a, b): (f64, f64)) -> [(f64, f64); 2] {
    let m = geom::mid_param(a, b);
    [(a, m), (m, b)]
}

/// **The part's distance to `face`, as trimmed** (module docs), with
/// `floor` halvings at most on either side and `cap` pairs read at most.
///
/// # Errors
///
/// A face with no window, or a part with no certified carrier.
pub fn part_to_face<T: geom_brep::ScalarLanes + CertifiedBounds + Decide>(
    body: &Body<T>,
    part: Part,
    face: FaceKey,
    band: Band,
    floor: u32,
    cap: usize,
) -> Result<Reading, String> {
    let started = std::time::Instant::now();
    let top = band.escalate();
    let window = window_of(body, face, Which::First, None).map_err(|e| format!("{e:?}"))?;
    let stored = body
        .face(face)
        .and_then(|f| f.surface().ok())
        .ok_or("no stored surface")?;
    let surface = &window.surface;
    let boundary = lift_boundary(body, face);
    let arcs: Vec<(Curve3<Interval>, (f64, f64))> = boundary
        .iter()
        .filter_map(|s| match s {
            BoundaryStop::Arc(a) => Some((a.0.clone(), (mid(a.1 .0), mid(a.1 .1)))),
            _ => None,
        })
        .collect();
    // The part: its carrier lifted and span, its point, or a segment.
    let lift3 = |p: [f64; 3]| Point3::new(Interval::from_f64(p[0]), Interval::from_f64(p[1]), Interval::from_f64(p[2]));
    let (carrier, span, point, seg): (
        Option<Curve3<Interval>>,
        (f64, f64),
        Option<Point3<Interval>>,
        Option<(Point3<Interval>, Point3<Interval>)>,
    ) = match part {
        Part::Edge(e) => {
            let c = body.proven_edge(e).certified().ok_or("no certified carrier")?;
            let (t0, t1) = c.params();
            (
                Some(c.carrier().map_scalar(geom_core::lift::Certified)),
                (mid(Interval::from_certified(t0)), mid(Interval::from_certified(t1))),
                None,
                None,
            )
        }
        Part::Vertex(v) => (
            None,
            (0.0, 0.0),
            body.get_vertex(v)
                .and_then(|x| body.get_point(x.point))
                .map(|p| p.map(Interval::from_certified)),
            None,
        ),
        Part::Segment(a, b) => (None, (0.0, 1.0), None, Some((lift3(a), lift3(b)))),
    };
    let splits = carrier.is_some() || seg.is_some();
    let at_seg = |(a, b): (Point3<Interval>, Point3<Interval>), t: Interval| a + (b - a) * t;
    let piece_box = |t: (f64, f64)| -> Point3<Interval> {
        if let Some(c) = &carrier {
            arc_box(c, t)
        } else if let Some(sg) = seg {
            at_seg(sg, Interval::from_bounds(t.0, t.1))
        } else {
            point.unwrap_or_else(|| lift3([f64::NAN; 3]))
        }
    };
    let piece_mid = |t: (f64, f64)| -> Point3<Interval> {
        let m = Interval::from_f64(geom::mid_param(t.0, t.1));
        if let Some(c) = &carrier {
            c.eval(m)
        } else if let Some(sg) = seg {
            at_seg(sg, m)
        } else {
            piece_box(t)
        }
    };
    // M6a: placement's margin at the trim's certified error (`ε`, the
    // band's zero: a bound on the edge's residual against its
    // description) instead of the band: `a1` the ball step alone, `a2`
    // both steps.
    let m6 = std::env::var("M6_PLACE").ok();
    let error_band = Band::new(band.zero() * 0.1, band.zero()).map_err(|e| format!("{e:?}"))?;
    let by_bound = std::env::var("M5_SPLIT").is_ok_and(|v| v == "bound");
    // Placement by side of the trim (`M5_PLACE=side`): a plane face whose
    // boundary arcs are all lines, as its chart polygon, read in f64.
    let across = std::env::var("M5_SPLIT").is_ok_and(|v| v == "across");
    let trim_poly: Option<Vec<((f64, f64), (f64, f64))>> = (matches!(surface, geom::Surface::Plane { .. })
        && arcs.iter().all(|(c, _)| matches!(c, Curve3::Line(_))))
    .then(|| {
        let at = |a: f64, b: f64| f3(surface.eval(Interval::from_f64(a), Interval::from_f64(b)));
        let o = at(0.0, 0.0);
        let sub = |x: [f64; 3], y: [f64; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
        let (a, b) = (sub(at(1.0, 0.0), o), sub(at(0.0, 1.0), o));
        let d = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
        let (aa, ab, bb) = (d(a, a), d(a, b), d(b, b));
        let det = aa * bb - ab * ab;
        let uv = |q: [f64; 3]| {
            let w = sub(q, o);
            let (wa, wb) = (d(w, a), d(w, b));
            ((wa * bb - wb * ab) / det, (wb * aa - wa * ab) / det)
        };
        arcs.iter()
            .map(|(c, t)| (uv(f3(c.eval(Interval::from_f64(t.0)))), uv(f3(c.eval(Interval::from_f64(t.1))))))
            .collect()
    });
    let side_poly = trim_poly
        .clone()
        .filter(|_| std::env::var("M5_PLACE").is_ok_and(|v| v == "side"));
    let mut memo: std::collections::BTreeMap<(u64, u64, u64, u64), CellRegion> =
        std::collections::BTreeMap::new();
    let (mut inside, mut outside, mut undecided) = (0, 0, 0);
    let mut region = |u: (f64, f64), v: (f64, f64)| -> CellRegion {
        let key = (u.0.to_bits(), u.1.to_bits(), v.0.to_bits(), v.1.to_bits());
        if let Some(&r) = memo.get(&key) {
            return r;
        }
        let r = match (window.region, &side_poly) {
            (super::Region::Whole, _) => CellRegion::Inside,
            (super::Region::Trimmed, Some(poly)) => side_region(poly, u, v),
            (super::Region::Trimmed, None) => match m6.as_deref() {
                Some("a1") => margined_region(body, face, stored, surface, &boundary, u, v, error_band, band),
                Some("a2") => margined_region(body, face, stored, surface, &boundary, u, v, error_band, error_band),
                _ => cell_region_lifted(body, face, (stored, surface, &boundary), u, v, band),
            },
        };
        match r {
            CellRegion::Inside => inside += 1,
            CellRegion::Outside => outside += 1,
            CellRegion::Undecided => undecided += 1,
        }
        memo.insert(key, r);
        r
    };
    let elem_box = |e: &Elem| match *e {
        Elem::Cell { u, v, .. } => surface.rect_enclosure(u, v),
        Elem::Arc { i, t, .. } => arc_box(&arcs[i].0, t),
    };
    // A plane's chart is affine: the cell's point nearest `p`.
    let plane = matches!(surface, geom::Surface::Plane { .. });
    let cell_point = |u: (f64, f64), v: (f64, f64), p: Point3<Interval>| -> Point3<Interval> {
        if plane {
            let at = |a: f64, b: f64| f3(surface.eval(Interval::from_f64(a), Interval::from_f64(b)));
            let o = at(0.0, 0.0);
            let a = {
                let q = at(1.0, 0.0);
                [q[0] - o[0], q[1] - o[1], q[2] - o[2]]
            };
            let b = {
                let q = at(0.0, 1.0);
                [q[0] - o[0], q[1] - o[1], q[2] - o[2]]
            };
            let w = {
                let q = f3(p);
                [q[0] - o[0], q[1] - o[1], q[2] - o[2]]
            };
            let d = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
            let (aa, ab, bb, wa, wb) = (d(a, a), d(a, b), d(b, b), d(w, a), d(w, b));
            let det = aa * bb - ab * ab;
            let (su, sv) = ((wa * bb - wb * ab) / det, (wb * aa - wa * ab) / det);
            let cu = su.clamp(u.0, u.1);
            let cv = sv.clamp(v.0, v.1);
            surface.eval(Interval::from_f64(cu), Interval::from_f64(cv))
        } else {
            let (cu, cv) = crate::cell_region::centre(u, v);
            surface.eval(Interval::from_f64(cu), Interval::from_f64(cv))
        }
    };
    let mut heap = BinaryHeap::new();
    let push = |heap: &mut BinaryHeap<Item>, piece: (f64, f64), pd: u32, elem: Elem| {
        let lower = separation(&piece_box(piece), &elem_box(&elem)).lo();
        heap.push(Item {
            lower,
            piece,
            piece_depth: pd,
            elem,
        });
    };
    push(
        &mut heap,
        span,
        0,
        Elem::Cell {
            u: window.u,
            v: window.v,
            depth: 0,
        },
    );
    // The exhibit phase: the part against the face's boundary arcs alone,
    // best first, until a point of the boundary is within the band's top
    // or every pair is past it. Its pairs bound nothing from below.
    let mut arc_heap = BinaryHeap::new();
    for (i, (_, t)) in arcs.iter().enumerate() {
        push(&mut arc_heap, span, 0, Elem::Arc { i, t: *t, depth: 0 });
    }
    let mut arc_pairs = 0usize;
    let mut arc_exhibit: Option<(f64, [f64; 3], [f64; 3])> = None;
    while let Some(item) = arc_heap.pop() {
        arc_pairs += 1;
        if item.lower > top || arc_pairs > cap {
            break;
        }
        let Elem::Arc { i, t, depth } = item.elem else { continue };
        let p = piece_mid(item.piece);
        let q = arcs[i].0.eval(Interval::from_f64(geom::mid_param(t.0, t.1)));
        let hi = separation(&p, &q).hi();
        if arc_exhibit.is_none_or(|(b, _, _)| hi < b) {
            arc_exhibit = Some((hi, f3(p), f3(q)));
        }
        if hi <= top || depth >= floor || item.piece_depth >= floor {
            break;
        }
        if splits && diam(piece_box(item.piece)) >= diam(arc_box(&arcs[i].0, t)) {
            for h in halves(item.piece) {
                push(&mut arc_heap, h, item.piece_depth + 1, item.elem);
            }
        } else {
            for h in halves(t) {
                push(&mut arc_heap, item.piece, item.piece_depth, Elem::Arc { i, t: h, depth: depth + 1 });
            }
        }
    }
    let mut out = Reading {
        verdict: "Clears",
        lower: f64::INFINITY,
        upper: f64::INFINITY,
        exhibit: None,
        depth_part: 0,
        depth_face: 0,
        pairs: 0,
        inside: 0,
        outside: 0,
        undecided: 0,
        seconds: 0.0,
    };
    let mut floored = false;
    if let Some((hi, p, q)) = arc_exhibit {
        out.upper = hi;
        out.exhibit = Some((p, q, "the face's boundary arc"));
        if hi <= top {
            out.verdict = "Refuses";
            out.pairs = arc_pairs;
            out.seconds = started.elapsed().as_secs_f64();
            return Ok(out);
        }
    }
    out.pairs = arc_pairs;
    while let Some(item) = heap.pop() {
        out.pairs += 1;
        let face_depth = match item.elem {
            Elem::Cell { depth, .. } | Elem::Arc { depth, .. } => depth,
        };
        out.depth_part = out.depth_part.max(item.piece_depth);
        out.depth_face = out.depth_face.max(face_depth);
        let is_cell = matches!(item.elem, Elem::Cell { .. });
        if item.lower > top {
            // Best first: every pair left is past the top too.
            if is_cell {
                out.lower = out.lower.min(item.lower);
            }
            for rest in heap.iter() {
                if matches!(rest.elem, Elem::Cell { .. }) {
                    out.lower = out.lower.min(rest.lower);
                }
            }
            break;
        }
        // Placement, and the bound from above where the element holds a
        // point decided on the face.
        let p = piece_mid(item.piece);
        let decided = match item.elem {
            Elem::Cell { u, v, .. } => match region(u, v) {
                CellRegion::Outside => continue,
                CellRegion::Inside => Some((cell_point(u, v, p), "cell decided Inside")),
                CellRegion::Undecided => None,
            },
            Elem::Arc { i, t, .. } => Some((
                arcs[i].0.eval(Interval::from_f64(geom::mid_param(t.0, t.1))),
                "the face's boundary arc",
            )),
        };
        if let Some((q, what)) = decided {
            let hi = separation(&p, &q).hi();
            if hi < out.upper {
                out.upper = hi;
                out.exhibit = Some((f3(p), f3(q), what));
            }
            if hi <= top {
                out.verdict = "Refuses";
                out.lower = out.lower.min(item.lower);
                break;
            }
        }
        if out.pairs >= cap {
            out.verdict = "Floor";
            out.lower = out.lower.min(item.lower);
            floored = true;
            break;
        }
        // Split the wider side.
        let pb = piece_box(item.piece);
        let eb = elem_box(&item.elem);
        let split_part = splits && diam(pb) >= diam(eb);
        if split_part {
            if item.piece_depth >= floor {
                out.verdict = "Floor";
                out.lower = out.lower.min(item.lower);
                floored = true;
                break;
            }
            for h in halves(item.piece) {
                push(&mut heap, h, item.piece_depth + 1, item.elem);
            }
        } else {
            if face_depth >= floor {
                out.verdict = "Floor";
                out.lower = out.lower.min(item.lower);
                floored = true;
                break;
            }
            match item.elem {
                Elem::Cell { u, v, depth } => {
                    let [u0, u1] = halves(u);
                    let [v0, v1] = halves(v);
                    // Across a trim edge only where it is the one trim
                    // edge the cell meets; else the wider halving.
                    let nearest_trim = trim_poly.as_ref().filter(|_| across).and_then(|poly| {
                        let met: Vec<_> = poly.iter().filter(|seg| segment_meets(seg, u, v)).collect();
                        match met.as_slice() {
                            [seg] => Some((seg.1 .0 - seg.0 .0, seg.1 .1 - seg.0 .1)),
                            _ => None,
                        }
                    });
                    let kids = if let Some((dx, dy)) = nearest_trim {
                        // Across the nearest trim edge: a cell stays long
                        // along it.
                        if dy.abs() >= dx.abs() { [(u0, v), (u1, v)] } else { [(u, v0), (u, v1)] }
                    } else if by_bound {
                        // The axis whose halving raises the pair's bound
                        // from below more (each half's bound, the lesser).
                        let lo = |a: (f64, f64), b: (f64, f64)| separation(&pb, &surface.rect_enclosure(a, b)).lo();
                        let by_u = lo(u0, v).min(lo(u1, v));
                        let by_v = lo(u, v0).min(lo(u, v1));
                        if by_u > by_v {
                            [(u0, v), (u1, v)]
                        } else if by_v > by_u {
                            [(u, v0), (u, v1)]
                        } else {
                            // Neither raises it: the wider halving.
                            let by_u = diam(surface.rect_enclosure(u0, v)).max(diam(surface.rect_enclosure(u1, v)));
                            let by_v = diam(surface.rect_enclosure(u, v0)).max(diam(surface.rect_enclosure(u, v1)));
                            if by_u <= by_v { [(u0, v), (u1, v)] } else { [(u, v0), (u, v1)] }
                        }
                    } else {
                        let by_u = diam(surface.rect_enclosure(u0, v)).max(diam(surface.rect_enclosure(u1, v)));
                        let by_v = diam(surface.rect_enclosure(u, v0)).max(diam(surface.rect_enclosure(u, v1)));
                        if by_u <= by_v { [(u0, v), (u1, v)] } else { [(u, v0), (u, v1)] }
                    };
                    for (cu, cv) in kids {
                        push(&mut heap, item.piece, item.piece_depth, Elem::Cell { u: cu, v: cv, depth: depth + 1 });
                    }
                }
                Elem::Arc { i, t, depth } => {
                    for h in halves(t) {
                        push(&mut heap, item.piece, item.piece_depth, Elem::Arc { i, t: h, depth: depth + 1 });
                    }
                }
            }
        }
    }
    if heap.is_empty() && out.verdict == "Clears" && !floored && out.lower == f64::INFINITY {
        out.lower = f64::INFINITY;
    }
    out.inside = inside;
    out.outside = outside;
    out.undecided = undecided;
    out.seconds = started.elapsed().as_secs_f64();
    Ok(out)
}

/// **A cell placed by side of the trim, in `f64`** (an estimate, not a
/// certified reading): `Undecided` where an edge of the chart polygon
/// meets the cell's rectangle, else `Inside` or `Outside` by the even-odd
/// count at its centre.
fn side_region(poly: &[((f64, f64), (f64, f64))], u: (f64, f64), v: (f64, f64)) -> CellRegion {
    if poly.iter().any(|seg| segment_meets(seg, u, v)) {
        return CellRegion::Undecided;
    }
    let (cx, cy) = (0.5 * (u.0 + u.1), 0.5 * (v.0 + v.1));
    let mut odd = false;
    for &((x0, y0), (x1, y1)) in poly {
        if (y0 > cy) != (y1 > cy) && cx < x0 + (x1 - x0) * (cy - y0) / (y1 - y0) {
            odd = !odd;
        }
    }
    if odd { CellRegion::Inside } else { CellRegion::Outside }
}

/// Whether the chart segment meets the rectangle `u × v` (f64).
fn segment_meets(seg: &((f64, f64), (f64, f64)), u: (f64, f64), v: (f64, f64)) -> bool {
    let meets = |&((x0, y0), (x1, y1)): &((f64, f64), (f64, f64))| {
        // Liang–Barsky clip of the segment to the rectangle.
        let (dx, dy) = (x1 - x0, y1 - y0);
        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
        for (p, q) in [(-dx, x0 - u.0), (dx, u.1 - x0), (-dy, y0 - v.0), (dy, v.1 - y0)] {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
            }
        }
        t0 <= t1
    };
    meets(seg)
}

/// **The probe's copy of cell placement** (`cell_region_lifted`), its
/// ball clearance decided at `ball_band` and its station placed at
/// `place_band`. The carrier's singular set is not read: kept to planes
/// and cylinders, whose sets are empty; any other carrier is `Undecided`.
#[allow(clippy::too_many_arguments)]
fn margined_region<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    stored: &geom::Surface<T>,
    surface: &geom::Surface<Interval>,
    boundary: &[BoundaryStop],
    u: (f64, f64),
    v: (f64, f64),
    ball_band: Band,
    place_band: Band,
) -> CellRegion {
    use crate::cell_region::Ball;
    if !matches!(surface, geom::Surface::Plane { .. } | geom::Surface::Cylinder { .. }) {
        return CellRegion::Undecided;
    }
    let (mu, mv) = crate::cell_region::centre(u, v);
    let station = surface.eval_at(mu, mv);
    let ball = Ball::holding(station, surface.rect_enclosure(u, v));
    for stop in boundary {
        let clear = match stop {
            BoundaryStop::Vertex(p) => ball.clear_of_point(*p, ball_band),
            BoundaryStop::Arc(a) => ball.clear_of_arc_as(&a.0, a.1, ball_band),
            BoundaryStop::Unreadable => false,
        };
        if !clear {
            return CellRegion::Undecided;
        }
    }
    let at = stored.eval_at(mu, mv);
    let placed = match stored {
        geom::Surface::Plane { frame, .. } => crate::contain::contfp(body, face, frame.axis(), at, place_band).ok(),
        _ => match crate::contain::curved_face_placement(body, face, at, place_band).ok() {
            Some(crate::contain::CurvedPlacement::Trim(at)) => at,
            _ => None,
        },
    };
    match placed {
        Some(crate::FaceContainment::In) => CellRegion::Inside,
        Some(crate::FaceContainment::Out) => CellRegion::Outside,
        _ => CellRegion::Undecided,
    }
}

/// What M6b's reading reached.
#[derive(Clone, Debug)]
pub struct BoundaryReading {
    /// `Clears`, `Refuses` or `Undecided` (the placed point not placed).
    pub verdict: &'static str,
    /// The least bound from below over the part against the face's
    /// boundary arcs (certified), and the pairs read.
    pub boundary_lower: f64,
    pub boundary_upper: f64,
    pub pairs: usize,
    /// The placed point (the foot on the carrier of the part's point
    /// nearest it, in f64) and where the kernel placed it at the band.
    pub foot: Option<[f64; 3]>,
    pub placed: &'static str,
    /// The part's distance to the carrier where the foot is In (f64 over
    /// the part's samples; a segment's ends exactly).
    pub surface: Option<f64>,
    pub seconds: f64,
}

/// **M6b: the part against the face's boundary, then one placed point.**
/// The boundary arcs are read curve against curve by the best-first
/// bracket of [`part_to_face`]'s exhibit phase, run to the end: certified
/// `separation` ends. Where the least bound passes the band's top, one
/// point is placed: on a plane face, the foot of the part's point nearest
/// the plane; the kernel places it (`contfp` at `band`). `In` reads the
/// part's distance to the plane; `Out` clears; anything else is
/// undecided. A curved face's foot is Newton's on its implicit residual
/// and is placed by the kernel's curved door.
///
/// # Errors
///
/// As [`part_to_face`], and a face that is no plane.
pub fn boundary_then_point<T: geom_brep::ScalarLanes + CertifiedBounds + Decide>(
    body: &Body<T>,
    part: Part,
    face: FaceKey,
    band: Band,
    cap: usize,
) -> Result<BoundaryReading, String> {
    let started = std::time::Instant::now();
    let top = band.escalate();
    let stored = body.face(face).and_then(|f| f.surface().ok()).ok_or("no stored surface")?;
    let plane_frame = match stored {
        geom::Surface::Plane { frame, .. } => Some(*frame),
        _ => None,
    };
    let lift3 = |p: [f64; 3]| Point3::new(Interval::from_f64(p[0]), Interval::from_f64(p[1]), Interval::from_f64(p[2]));
    let arcs: Vec<(Curve3<Interval>, (f64, f64))> = lift_boundary(body, face)
        .iter()
        .filter_map(|s| match s {
            BoundaryStop::Arc(a) => Some((a.0.clone(), (mid(a.1 .0), mid(a.1 .1)))),
            _ => None,
        })
        .collect();
    let (carrier, span, seg, point) = match part {
        Part::Edge(e) => {
            let c = body.proven_edge(e).certified().ok_or("no certified carrier")?;
            let (t0, t1) = c.params();
            (
                Some(c.carrier().map_scalar(geom_core::lift::Certified)),
                (mid(Interval::from_certified(t0)), mid(Interval::from_certified(t1))),
                None,
                None,
            )
        }
        Part::Vertex(v) => (
            None,
            (0.0, 0.0),
            None,
            body.get_vertex(v).and_then(|x| body.get_point(x.point)).map(|p| p.map(Interval::from_certified)),
        ),
        Part::Segment(a, b) => (None, (0.0, 1.0), Some((lift3(a), lift3(b))), None),
    };
    let piece_box = |t: (f64, f64)| -> Point3<Interval> {
        if let Some(c) = &carrier {
            arc_box(c, t)
        } else if let Some((a, b)) = seg {
            a + (b - a) * Interval::from_bounds(t.0, t.1)
        } else {
            point.unwrap_or_else(|| lift3([f64::NAN; 3]))
        }
    };
    let piece_mid = |t: (f64, f64)| -> Point3<Interval> {
        let m = Interval::from_f64(geom::mid_param(t.0, t.1));
        if let Some(c) = &carrier {
            c.eval(m)
        } else if let Some((a, b)) = seg {
            a + (b - a) * m
        } else {
            piece_box(t)
        }
    };
    let splits = carrier.is_some() || seg.is_some();
    let mut heap = BinaryHeap::new();
    for (i, (c, t)) in arcs.iter().enumerate() {
        heap.push(Item {
            lower: separation(&piece_box(span), &arc_box(c, *t)).lo(),
            piece: span,
            piece_depth: 0,
            elem: Elem::Arc { i, t: *t, depth: 0 },
        });
    }
    let mut out = BoundaryReading {
        verdict: "Clears",
        boundary_lower: f64::INFINITY,
        boundary_upper: f64::INFINITY,
        pairs: 0,
        foot: None,
        placed: "not asked",
        surface: None,
        seconds: 0.0,
    };
    while let Some(item) = heap.pop() {
        out.pairs += 1;
        if item.lower > top {
            out.boundary_lower = item.lower;
            break;
        }
        let Elem::Arc { i, t, depth } = item.elem else { continue };
        let hi = separation(&piece_mid(item.piece), &arcs[i].0.eval(Interval::from_f64(geom::mid_param(t.0, t.1)))).hi();
        out.boundary_upper = out.boundary_upper.min(hi);
        if hi <= top {
            out.verdict = "Refuses";
            out.boundary_lower = item.lower;
            out.seconds = started.elapsed().as_secs_f64();
            return Ok(out);
        }
        if out.pairs >= cap || depth >= 60 || item.piece_depth >= 60 {
            out.verdict = "Undecided";
            out.boundary_lower = item.lower;
            out.seconds = started.elapsed().as_secs_f64();
            return Ok(out);
        }
        let pb = piece_box(item.piece);
        if splits && diam(pb) >= diam(arc_box(&arcs[i].0, t)) {
            for h in halves(item.piece) {
                let lower = separation(&piece_box(h), &arc_box(&arcs[i].0, t)).lo();
                heap.push(Item { lower, piece: h, piece_depth: item.piece_depth + 1, elem: item.elem });
            }
        } else {
            for h in halves(t) {
                let lower = separation(&pb, &arc_box(&arcs[i].0, h)).lo();
                heap.push(Item { lower, piece: item.piece, piece_depth: item.piece_depth, elem: Elem::Arc { i, t: h, depth: depth + 1 } });
            }
        }
    }
    // The one placed point: the part's point nearest the carrier, its
    // foot. A plane's foot is the projection; any other carrier's is
    // twenty Newton steps on its implicit residual (f64).
    let samples: Vec<[f64; 3]> = (0..=1024)
        .map(|i| {
            let t = span.0 + (span.1 - span.0) * f64::from(i) / 1024.0;
            f3(piece_mid((t, t)))
        })
        .collect();
    let foot_of = |q: [f64; 3]| -> Option<([f64; 3], f64)> {
        if let Some(frame) = &plane_frame {
            let n = frame.axis().map(|x| Interval::from_certified(x));
            let n = [mid(n.x), mid(n.y), mid(n.z)];
            let o = f3(frame.origin().map(Interval::from_certified));
            let h = (q[0] - o[0]) * n[0] + (q[1] - o[1]) * n[1] + (q[2] - o[2]) * n[2];
            return Some(([q[0] - h * n[0], q[1] - h * n[1], q[2] - h * n[2]], h.abs()));
        }
        let s = stored.map_scalar(geom_core::lift::Certified);
        let mut f = q;
        for _ in 0..20 {
            let at = lift3(f);
            let r = mid(geom_brep::implicit::implicit_residual(&s, at));
            let g = geom_brep::implicit::implicit_gradient(&s, at);
            let g = [mid(g.x), mid(g.y), mid(g.z)];
            let gg = g[0] * g[0] + g[1] * g[1] + g[2] * g[2];
            if !(gg > 0.0) || !r.is_finite() {
                return None;
            }
            f = [f[0] - g[0] * r / gg, f[1] - g[1] * r / gg, f[2] - g[2] * r / gg];
        }
        let d = ((q[0] - f[0]).powi(2) + (q[1] - f[1]).powi(2) + (q[2] - f[2]).powi(2)).sqrt();
        Some((f, d))
    };
    let (foot, h) = samples
        .iter()
        .filter_map(|&q| foot_of(q))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or("no foot")?;
    out.foot = Some(foot);
    // A part more than the band's top from the carrier itself is more
    // than that from the face: no point is placed.
    if h > top {
        out.placed = "not needed (carrier past the band)";
        out.surface = Some(h);
        out.seconds = started.elapsed().as_secs_f64();
        return Ok(out);
    }
    let at = Point3::new(T::from_f64(foot[0]), T::from_f64(foot[1]), T::from_f64(foot[2]));
    // `M6B_MARGIN=error`: the point placed at the trim's certified error
    // (the band's zero, `ε`) instead of the band, as `margined_region`'s
    // `a2`.
    let place_band = if std::env::var("M6B_MARGIN").is_ok_and(|m| m == "error") {
        Band::new(band.zero() * 0.1, band.zero()).map_err(|e| format!("{e:?}"))?
    } else {
        band
    };
    let placed = match stored {
        geom::Surface::Plane { frame, .. } => crate::contain::contfp(body, face, frame.axis(), at, place_band).ok(),
        _ => match crate::contain::curved_face_placement(body, face, at, place_band) {
            Ok(crate::contain::CurvedPlacement::Trim(at)) => at,
            Ok(crate::contain::CurvedPlacement::OffCarrier) => Some(crate::FaceContainment::Out),
            Err(_) => None,
        },
    };
    out.placed = match placed {
        Some(crate::FaceContainment::In) => "In",
        Some(crate::FaceContainment::Out) => "Out",
        Some(crate::FaceContainment::OnEdge(_)) => "OnEdge",
        Some(crate::FaceContainment::OnVertex(_)) => "OnVertex",
        None => "refused (escalated or unread)",
    };
    match out.placed {
        "In" => {
            out.surface = Some(h);
            if h <= top {
                out.verdict = "Refuses";
            }
        }
        "Out" => {}
        _ => out.verdict = "Undecided",
    }
    out.seconds = started.elapsed().as_secs_f64();
    Ok(out)
}
