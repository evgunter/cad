//! **Whether a body is nowhere past a plane** by more than the band's zero
//! ([`read`]), whatever it touches it at: a point, an edge, a line of a wall
//! or a whole face. No touch is looked for, so none is classified.
//!
//! The faces are read one by one, after their edges:
//!
//! - **An edge.** Its curve's own two ends, which can stand off its vertices
//!   by the band's zero. A line is between them; a spline is read by
//!   [`lowest`]; any other by its cover along the normal.
//! - **A face ruled by lines** ([`ruled`]): each point is on a segment between
//!   two points of its edges.
//! - **A spline wall** ([`lowest`]): its Bézier cells, over the window its trim
//!   lies in.
//! - **Any other kind** is read by the caller's `clear`, a face wholly off the
//!   plane.
//!
//! What is not shown says nothing of the body, and the caller goes on with the
//! reading it has for a plane that cuts.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use geom::Surface;
use geom_core::k_stats::{Wanting, one_sided};
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};
use geom_core::{Band, Decide, Margin, Point3, Real, SizedPass, UnitVec3};

use super::{Cell, Heights, Over, StandsOnRead, chart_cells};
use crate::PlaneSide;
use crate::body::Body;
use crate::chain_parity::Side;
use crate::cover::{Trough, edge_cover, trough_of};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::spline_trim::{Rect, curve_cells};

/// The cells that [`lowest`] makes of one spline by halving. Those it is given
/// are the spline's own, and read whatever their number.
// work-bound: cap — the split refuses, naming the bound (`SplitReduceError::SideSpent`)
pub(crate) const CELLS: Cap = Cap::new(
    &Counted {
        name: "one_side_cells",
        unit: "cells halved from a spline's",
    },
    4096,
);

/// **Whether no point of `body` is past the plane from `side`**, with the
/// vertices already decided there or on the plane. `clear` says that a face of
/// a kind with no reading here is off the plane on `side`.
///
/// # Errors
///
/// The spline whose cells ran out, and the bound. The body may be on `side`
/// or across.
pub(crate) fn read<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (origin, normal): (Point3<T>, UnitVec3<T>),
    side: PlaneSide,
    clear: impl Fn(FaceKey) -> bool,
    band: Band,
) -> Result<bool, (EntityId, RanOut)> {
    let up = match side {
        PlaneSide::Above => normal.get(),
        PlaneSide::Below => -normal.get(),
        PlaneSide::On => return Ok(false),
    };
    let over = Over { origin, up };
    let mut least: Option<T::Value> = None;
    for edge in body.edge_views() {
        // question-mark: not-a-search — every edge has to be held, so one whose
        // bound ran out leaves the body unanswered whatever the others are.
        let read = edge_least(body, edge.key(), over, band)
            .map_err(|out| (EntityId::Edge(edge.key()), out))?;
        let Some(low) = read else {
            return Ok(false);
        };
        least = Some(least.map_or(low, |l| l.min(low)));
    }
    let Some(least) = least else {
        return Ok(false);
    };
    for face in body.face_views() {
        let Ok(surface) = face.surface() else {
            return Ok(false);
        };
        let shown = match surface {
            _ if ruled(surface.kind()) => true,
            Surface::Nurbs(chart) => {
                let cells = chart_cells(body, face.key(), (surface, chart), band);
                let Some((cells, patches, trim)) = cells else {
                    return Ok(false);
                };
                // question-mark: not-a-search — a face with no trim places nothing.
                let place = |at| match trim.as_ref()?.place(&patches, at, band) {
                    Side::In => Some(true),
                    Side::Out => Some(false),
                    Side::Near(_) => None,
                };
                // question-mark: not-a-search — every face has to be held, as an edge.
                lowest(cells, (over.values(), least), place, (CELLS, band))
                    .map_err(|out| (EntityId::Face(face.key()), out))?
                    .is_some()
            }
            _ => clear(face.key()),
        };
        if !shown {
            return Ok(false);
        }
    }
    Ok(true)
}

/// **Whether a face of `kind` is ruled**, each of its points on a segment of
/// a line between two points of its edges, which so bound its height over a
/// plane.
pub(crate) const fn ruled(kind: geom::SurfaceKind) -> bool {
    match kind {
        geom::SurfaceKind::Plane
        | geom::SurfaceKind::Cylinder
        | geom::SurfaceKind::EllipticCylinder
        | geom::SurfaceKind::Cone => true,
        geom::SurfaceKind::Sphere
        | geom::SurfaceKind::Spheroid
        | geom::SurfaceKind::Torus
        | geom::SurfaceKind::Spindle
        | geom::SurfaceKind::Nurbs
        | geom::SurfaceKind::Approx => false,
    }
}

const WHY: &str = "a proof: a body not shown on one side goes on to the reading of a plane that \
                   cuts, which finds the same of a body that is";

/// Whether a height is nowhere past the plane by more than the band's zero,
/// however far short of it. One in the gap past the plane is not.
fn held<V: Decide>(name: StandsOnRead, height: V, band: Band, wanting: &mut Wanting) -> bool {
    // How far past it is, and nought where it is not.
    let read = one_sided(name, Margin::of(height.min(V::zero())), band, WHY);
    wanting.note(&read);
    read.prunes(SizedPass::Zero).is_some()
}

/// A height that no point of `edge` is below, [`held`]; `None` where that is
/// not shown.
fn edge_least<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    over: Over<T>,
    band: Band,
) -> Result<Option<T::Value>, RanOut> {
    let Some(curve) = body.edge(edge).and_then(|e| e.certified()) else {
        return Ok(None);
    };
    let is_held = |low| held(StandsOnRead::EdgeLeast, low, band, &mut Wanting::default());
    let (t0, t1) = curve.params();
    let own = [t0, t1].map(|t| over.height(curve.carrier().eval(t)).without_tangent());
    if !own.into_iter().all(is_held) {
        return Ok(None);
    }
    let least = own[0].min(own[1]);
    // cover-reader: namesake — the critical points of an edge's height, and no cover
    match trough_of(body, edge) {
        Some(Trough::Ends) => Ok(Some(least)),
        Some(Trough::Spline(curve, (t0, t1))) => {
            let span = (t0.value_channel(), t1.value_channel());
            let Some(cells) = curve_cells(&curve.value_view(), span) else {
                return Ok(None);
            };
            // The span is the edge, so every end of a cell is on it.
            lowest(cells, (over.values(), least), |_| Some(true), (CELLS, band))
        }
        _ => {
            // cover-reader: refuses — the whole cover must be nowhere past the plane: a looser one leaves the body to the reading of a plane that cuts
            let Ok(cover) = edge_cover(body, edge) else {
                return Ok(None);
            };
            let low = cover.range_along(over.origin, over.up).0.without_tangent();
            Ok(is_held(low).then_some(low))
        }
    }
}

/// **A height that no point of a spline is below**, [`held`]: of a wall over
/// the window of its trim or of an edge over its span, whose edges or ends are
/// nowhere below `ends`. `None` where that is not shown.
///
/// A cell is done with where
///
/// - its control heights, which it lies within, are all in the band's zero of
///   the plane or above it; or
/// - its height rises along it ([`Cell::least`]), so that a point of the wall
///   inside its edges is not the least one: a wall that runs past the plane
///   across an edge is held by the edge, with nothing placed; or
/// - none of it is in the face.
///
/// `place` says whether a part of the chart is in the face, whole, or off it.
/// A corner of a cell is a point of the carrier, at a control height. One not
/// held that is in the face, or not placed, ends the reading: no halving
/// changes it. Where one is off the face the cell is halved both ways, to part
/// what is in the face from what is not. With every corner held only the net is
/// low, by how much the cell bends, and the cell is halved along the channel it
/// bends most in: a wall that touches the plane along a line of its chart takes
/// cells that double in width away from the line.
///
/// The cell of the lowest net is halved first, so that a point past the plane
/// is met early. The order moves no reading that answers.
///
/// [`super::rises`] is the same descent for a wall that meets the plane in its
/// edges alone: it allows no touch inside, and places nothing.
fn lowest<V: Decide<Value = V>>(
    cells: Vec<Cell<V>>,
    (over, ends): (Over<V>, V),
    place: impl Fn(Rect) -> Option<bool>,
    (cap, band): (Cap, Band),
) -> Result<Option<V>, RanOut> {
    let mut work = Counter::new(Allowed::fixed(cap));
    let mut wanting = Wanting::default();
    let mut low = ends;
    let mut open = BinaryHeap::new();
    let mut read = cells;
    let search = geom_core::work::Search::open();
    loop {
        search.round();
        for cell in read {
            let net = Net::of(cell, over);
            match net.shown((over, ends), &place, band, &mut wanting) {
                CellRead::Held(height) => low = low.min(height),
                CellRead::Off => {}
                CellRead::Halved { both } => open.push(Open { net, both }),
                CellRead::Never => return Ok(None),
            }
        }
        let Some(Open { net, both }) = open.pop() else {
            return Ok(Some(low));
        };
        read = if both {
            net.cell.halved()
        } else {
            net.cell.halved_along(net.bends_along_u())
        };
        if !work.admits(read.len()) {
            wanting.rests();
            return Err(work.ran_out());
        }
        work.spend(read.len());
    }
}

/// What one cell shows ([`lowest`]).
enum CellRead<V> {
    /// No point of the face in it is below this height, which is held.
    Held(V),
    /// None of it is in the face.
    Off,
    /// Its halves may show it: along both channels, or the one it bends in.
    Halved { both: bool },
    /// Neither it nor its halves do.
    Never,
}

/// A cell that is still to be halved, the lowest first.
struct Open<V: Real> {
    net: Net<V>,
    both: bool,
}

impl<V: Real> PartialEq for Open<V> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl<V: Real> Eq for Open<V> {}

impl<V: Real> PartialOrd for Open<V> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<V: Real> Ord for Open<V> {
    /// Reversed, so that the heap's greatest is the lowest.
    fn cmp(&self, other: &Self) -> Ordering {
        other.net.order.total_cmp(&self.net.order)
    }
}

/// A cell with its control heights.
struct Net<V: Real> {
    cell: Cell<V>,
    heights: Vec<V>,
    least: V,
    /// Where the cell stands in the order they are halved in.
    order: f64,
}

impl<V: Decide<Value = V>> Net<V> {
    fn of(cell: Cell<V>, over: Over<V>) -> Self {
        let heights = Heights::of(&cell.patch, over).heights();
        let least = heights.iter().copied().fold(heights[0], V::min);
        let order = least.structure_ends().map_or(f64::NEG_INFINITY, |e| e.lo());
        Self {
            cell,
            heights,
            least,
            order,
        }
    }

    /// What the cell shows ([`lowest`]).
    fn shown(
        &self,
        (over, ends): (Over<V>, V),
        place: &impl Fn(Rect) -> Option<bool>,
        band: Band,
        wanting: &mut Wanting,
    ) -> CellRead<V> {
        if held(StandsOnRead::Rise, self.least, band, wanting) {
            return CellRead::Held(self.least);
        }
        if let Some(height) = self.cell.least((over, ends), band, wanting) {
            return CellRead::Held(height);
        }
        let mut both = false;
        for (height, corner) in self.corners() {
            if held(StandsOnRead::Rise, height, band, wanting) {
                continue;
            }
            if place(corner) != Some(false) {
                return CellRead::Never;
            }
            both = true;
        }
        let patch = &self.cell.patch;
        if both && place(patch.rect) == Some(false) {
            return CellRead::Off;
        }
        let extent = patch.extent();
        if extent.is_nan() || extent <= band.escalate() {
            return CellRead::Never;
        }
        CellRead::Halved { both }
    }

    /// The height of each corner, and its place on the chart.
    fn corners(&self) -> [(V, Rect); 4] {
        let (pu, pv, r) = (self.cell.patch.pu, self.cell.patch.pv, self.cell.patch.rect);
        [
            (0, 0, (r.u.0, r.v.0)),
            (0, pv, (r.u.0, r.v.1)),
            (pu, 0, (r.u.1, r.v.0)),
            (pu, pv, (r.u.1, r.v.1)),
        ]
        .map(|(i, j, (u, v))| (self.heights[i * (pv + 1) + j], Rect::point(u, v)))
    }

    /// Whether the control heights bend more along `u` than along `v`, by
    /// their greatest second difference. It picks what is halved, and no
    /// reading.
    fn bends_along_u(&self) -> bool {
        let (rows, columns) = (self.cell.patch.pu + 1, self.cell.patch.pv + 1);
        let at = |i: usize, j: usize| {
            (self.heights[i * columns + j].structure_ends()).map_or(f64::NAN, |e| e.lo())
        };
        let bend = |a: f64, b: f64, c: f64| (a - 2.0 * b + c).abs();
        let along_u = (2..rows)
            .flat_map(|i| (0..columns).map(move |j| (i, j)))
            .map(|(i, j)| bend(at(i - 2, j), at(i - 1, j), at(i, j)))
            .fold(0.0, f64::max);
        let along_v = (0..rows)
            .flat_map(|i| (2..columns).map(move |j| (i, j)))
            .map(|(i, j)| bend(at(i, j - 2), at(i, j - 1), at(i, j)))
            .fold(0.0, f64::max);
        along_u >= along_v
    }
}

#[cfg(test)]
#[path = "one_side_rows.rs"]
mod rows;
