//! **A flat face against a region that flat sides bound**, less its hollows,
//! the insides of tubes and balls: the reading a door takes of another piece
//! against material it adds (the blend's bands, the draft's cells).
//!
//! [`FlatFace::no_deeper`] has two readings, and either suffices:
//!
//! - **by the outline**, a plane face with a straight one, clipped by the
//!   region's sides. What is left lies in the hull of the clip's corners, so
//!   where no corner is left, or every one is within one hollow, which is
//!   convex, the face comes no deeper than the band's zero width: it touches
//!   the region at most;
//! - **by the edges**, for a face with a window or a notch round the region:
//!   each of them, all straight, clipped so. Where none comes deeper, the face
//!   covers each part of its plane's section of the region whole or not at
//!   all. The section is convex, and less one hollow each part of it still has
//!   a corner of the section, so where every such corner is out of the solid
//!   the face covers none. Less two hollows a part can have no such corner, so
//!   this reading is of a region with one at most.

use geom::{Frame, Surface};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Bounds, Point3, Real, Vec3, bracket_mid};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey};

/// The place at the middle of `x`'s brackets.
#[must_use]
// sole-bounds: selection — the middle of a bracket, which picks a place to read
pub fn middle<T: Bounds>(x: Point3<T>) -> [f64; 3] {
    let mid = |x: T| bracket_mid((certified_lo(x), certified_hi(x)));
    x.to_array().map(mid)
}

/// **One side of a region**: the points `x` with `(x − at)·out ≤ 0`, `out`
/// unit.
#[derive(Clone, Copy, Debug)]
pub struct HalfSpace<T: Real> {
    /// A point of the plane.
    pub at: Point3<T>,
    /// The plane's unit normal, out of the region.
    pub out: Vec3<T>,
}

impl<T: Real> HalfSpace<T> {
    /// How far `x` is past the plane.
    #[must_use]
    pub fn past(&self, x: Point3<T>) -> T {
        (x - self.at).dot(self.out)
    }
}

/// What a region's flat sides hold and it does not: a round part whose
/// inside is no part of it.
#[derive(Clone, Copy, Debug)]
pub enum Hollow<T: Real> {
    /// The inside of the tube of radius `r` about `axis`.
    Tube {
        /// The tube's axis, its direction unit.
        axis: geom::Line<T>,
        /// The tube's radius.
        r: T,
    },
    /// The inside of the ball of radius `r` about `o`.
    Ball {
        /// The ball's centre.
        o: Point3<T>,
        /// The ball's radius.
        r: T,
    },
}

impl<T: Real> Hollow<T> {
    /// How deep `x` is in the hollow.
    fn depth(&self, x: Point3<T>) -> T {
        match self {
            Self::Tube { axis, r } => *r - axis.distance(x),
            Self::Ball { o, r } => *r - (x - *o).norm(),
        }
    }
}

/// **A region with flat sides, less its hollows**, in the box from `lo` to
/// `hi`, which holds it.
#[derive(Clone, Debug)]
pub struct FlatRegion<T: Real> {
    /// Its flat sides.
    pub sides: Vec<HalfSpace<T>>,
    /// The round parts taken out of it.
    pub hollows: Vec<Hollow<T>>,
    /// The low corner of the box.
    pub lo: Point3<T>,
    /// The high corner of the box.
    pub hi: Point3<T>,
}

/// A plane by a point of it, its unit normal, and two directions of it, unit
/// and square to each other.
#[derive(Clone, Copy, Debug)]
pub struct Sheet<T: Real> {
    /// A point of the plane.
    pub at: Point3<T>,
    /// Its unit normal.
    pub normal: Vec3<T>,
    /// Two directions in it.
    pub axes: [Vec3<T>; 2],
}

impl<T: Real> Sheet<T> {
    /// The plane of a frame.
    #[must_use]
    pub fn of(frame: &Frame<T>) -> Self {
        Self {
            at: frame.origin(),
            normal: frame.axis(),
            axes: [frame.u_ref(), frame.v_ref()],
        }
    }
}

/// The corners of `polygon` cut to where it is `set` inside `side`, whose
/// hull holds all of the polygon's region there: a corner is dropped only
/// where it is certainly past the plane, and each edge that leaves one so is
/// cut at the plane.
// sole-bounds: selection — which corners are certainly past a plane; one that may be is kept, which
// only widens what is read
fn cut<T: Bounds>(polygon: &[Point3<T>], side: &HalfSpace<T>, set: T) -> Vec<Point3<T>> {
    let past = |x: Point3<T>| side.past(x) + set;
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        let (ga, gb) = (past(a), past(b));
        let (out_a, out_b) = (certified_lo(ga) > 0.0, certified_lo(gb) > 0.0);
        if !out_a {
            kept.push(a);
        }
        if out_a != out_b {
            kept.push(a + (b - a) * (ga / (ga - gb)));
        }
    }
    kept
}

// sole-bounds: selection — `cut`'s own reading, side by side, of a square that holds the region's
// box
impl<T: Bounds> FlatRegion<T> {
    /// The corners of the region's section by `sheet`, its flat sides each
    /// cut in by `set`, in order: cut from a square that holds the box.
    #[must_use]
    pub fn section(&self, sheet: &Sheet<T>, set: T) -> Vec<Point3<T>> {
        let middle = self.lo.mid(self.hi);
        let half = (self.hi - self.lo).norm();
        let at = middle - sheet.normal * (middle - sheet.at).dot(sheet.normal);
        let [u, v] = sheet.axes.map(|d| d * half);
        self.cut_by_all(vec![at + u + v, at - u + v, at - u - v, at + u - v], set)
    }

    /// `polygon` cut by each flat side ([`cut`]).
    fn cut_by_all(&self, polygon: Vec<Point3<T>>, set: T) -> Vec<Point3<T>> {
        let sides = self.sides.iter();
        sides.fold(polygon, |polygon, side| cut(&polygon, side, set))
    }
}

/// **A plane face as it is clipped**: its plane, and the corners of each of
/// its cycles whose edges are all straight, as the cycle walks them, the
/// outer cycle first.
#[derive(Clone, Debug)]
pub struct FlatFace<T: Real> {
    /// Its plane.
    pub sheet: Sheet<T>,
    cycles: Vec<Option<Vec<Point3<T>>>>,
}

impl<T: Real> FlatFace<T> {
    /// `face` of `body`; `None` where it is not flat.
    ///
    /// # Errors
    ///
    /// The face, or the cell of its boundary, that does not resolve.
    pub fn of(body: &Body<T>, face: FaceKey) -> Result<Option<Self>, EntityId> {
        let surface = body.face_surface(face).map_err(|_| EntityId::Face(face))?;
        let Surface::Plane { frame } = surface else {
            return Ok(None);
        };
        let mut cycles = Vec::new();
        let view = body.face(face).ok_or(EntityId::Face(face))?;
        for (lp, l, role) in view.loops() {
            let cycle = match l.boundary {
                crate::LoopBoundary::Empty { .. } => None,
                crate::LoopBoundary::Cycle { first } => {
                    let mut corners = Some(Vec::new());
                    for he in body.loop_cycle(first).ok_or(EntityId::Loop(lp))? {
                        let half = body.get_half_edge(he).ok_or(EntityId::HalfEdge(he))?;
                        let curve = body
                            .stored_curve(half.edge)
                            .map_err(|_| EntityId::Edge(half.edge))?;
                        let straight = matches!(curve.carrier(), geom::Curve3::Line(_));
                        let start = body.get_vertex(half.start);
                        let at = *start
                            .and_then(|v| body.get_point(v.point))
                            .ok_or(EntityId::Vertex(half.start))?;
                        corners = corners.filter(|_| straight).map(|mut corners| {
                            corners.push(at);
                            corners
                        });
                    }
                    corners
                }
            };
            if role.is_outer() {
                cycles.insert(0, cycle);
            } else {
                cycles.push(cycle);
            }
        }
        Ok(Some(Self {
            sheet: Sheet::of(frame),
            cycles,
        }))
    }

    /// The same face on the value channel.
    #[must_use]
    pub fn without_tangent(&self) -> FlatFace<T::Value> {
        let place = |x: Point3<T>| x.map(Real::without_tangent);
        let along = |d: Vec3<T>| d.map(Real::without_tangent);
        let Sheet { at, normal, axes } = self.sheet;
        FlatFace {
            sheet: Sheet {
                at: place(at),
                normal: along(normal),
                axes: axes.map(along),
            },
            cycles: self
                .cycles
                .iter()
                .map(|c| Some(c.as_ref()?.iter().copied().map(place).collect()))
                .collect(),
        }
    }
}

// sole-bounds: selection — whether each corner of a clip is certainly past a side or within a
// hollow; one that is not leaves the face unread, which says nothing of it
impl<T: Bounds> FlatFace<T> {
    /// **Whether the face, of another solid, comes no deeper into `region`
    /// than `set`** (module docs), `out` telling whether a place is certainly
    /// out of that solid. `false` says nothing.
    pub fn no_deeper(
        &self,
        region: &FlatRegion<T>,
        set: T,
        out: impl Fn(Point3<T>) -> bool,
    ) -> bool {
        let Some(Some(outer)) = self.cycles.first() else {
            return false;
        };
        // Within a hollow, whose outside is not convex, to `set`.
        let within = |h: &Hollow<T>, x| certified_lo(h.depth(x) + set) >= 0.0;
        let hull_is_out = |corners: Vec<Point3<T>>| {
            let left = region.cut_by_all(corners, set);
            let held = |h: &Hollow<T>| left.iter().all(|&x| within(h, x));
            left.is_empty() || region.hollows.iter().any(held)
        };
        let by_edges = || {
            let edges_out = |cycle: &Option<Vec<Point3<T>>>| {
                cycle.as_ref().is_some_and(|corners| {
                    let next = corners.iter().cycle().skip(1);
                    let mut edges = corners.iter().zip(next);
                    edges.all(|(&a, &b)| hull_is_out(vec![a, b]))
                })
            };
            region.hollows.len() <= 1
                && self.cycles.iter().all(edges_out)
                && region
                    .section(&self.sheet, set)
                    .into_iter()
                    .all(|x| region.hollows.iter().any(|h| within(h, x)) || out(x))
        };
        hull_is_out(outer.clone()) || by_edges()
    }
}
