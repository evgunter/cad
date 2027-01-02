//! **How the material pairs the sheets of edges that lie on one run**, where
//! the edges pair them otherwise (`crates/topo/README.md`, tier 3: where more
//! than two sheets meet along a line, the material says what the edges are).
//!
//! Go round the run once. A sheet is where material begins or where it ends,
//! and each edge joins one of each: its wedge runs from the sheet on its one
//! half to the sheet on the other. The boundary of a solid begins and ends
//! its material by turns. So the sheets say by themselves which wedges there
//! are: each runs from a sheet where material begins to the next one on, where
//! it ends. That is one answer for a line and a curve alike, for any number of
//! edges, and whatever made them.
//!
//! [`Runs::exchange`] compares that with what the edges are. Two edges that
//! bound the material between them as two disjoint wedges agree with it. Where
//! two wedges overlap, each edge holds the wrong end, and the answer is an
//! exchange of two half-edges that run one way along the run, one of each
//! edge: each takes the other's place on the other's face.
//!
//! Three cases are not answered here, and the result gate refuses their
//! overlap (`BooleanError::CoincidentWedges`):
//!
//! - the sheets do not begin and end by turns, so no exchange makes a
//!   boundary of them;
//! - a side is not read, so nothing is known of it;
//! - the two half-edges do not end together, so neither fits where the other
//!   is. *Not yet*: the longer edge would be divided at the other's end first
//!   (`work/cleavetail/an-edge-that-runs-past-anothers-end-keeps-its-sheets-there.md`).

use geom_brep::curve_pair::{Hit, Span};
use geom_brep::{EdgeReach, sector_shape};
use geom_core::{Band, Bounds, Point3, UnitVec3};

use super::{
    EdgeAt, Wedge, curved_edge_at, edge_geo, edge_is_line, line_edge_at, strictly_inside, wedge,
};
use crate::body::Body;
use crate::entity::{EdgeKey, HalfEdgeKey};

/// Every two edges of a body that lie along one run of a line or a curve, each
/// with a point inside the run.
pub(crate) struct Runs<T: geom_core::Real> {
    pairs: Vec<([EdgeKey; 2], Point3<T>)>,
}

/// An exchange that the material asks for ([`Runs::exchange`]).
pub(crate) struct Exchange {
    /// Two half-edges of two edges that run one way and end together.
    pub(crate) halves: [HalfEdgeKey; 2],
    /// Every edge that passes one point of their run.
    pub(crate) run: Vec<EdgeKey>,
}

/// One edge at a point of the run, its material's turn read the way the first
/// edge of the run goes.
struct Side<T: geom_core::Real> {
    /// Its half-edge that goes that way: the one on the face where the
    /// wedge ends.
    ends_on: HalfEdgeKey,
    wedge: Wedge<T>,
    reach: EdgeReach<T>,
    straight: bool,
}

/// Where a point lies on an edge that passes it.
enum Place<T> {
    Inside(T),
    AtAnEnd,
}

impl<T: geom::StoresFoot + Bounds> Runs<T> {
    /// The runs of `body`. One class of edges whose runs are not all read has
    /// none here: what stands on them is the result gate's to refuse.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the two overlap
    // passes, which read the edges' boxes; reads no bracket of its own
    pub(crate) fn of(body: &Body<T>, band: Band) -> Self {
        let lines = super::collinear_overlaps(body, band).unwrap_or_default();
        let pad = crate::boxes::sweep_pad(band);
        // cover-reader: prunes — the curved edges' padded boxes pick the pairs the one-curve reading is asked of: a loose box only asks more pairs
        let boxed = |e| crate::boxes::edge_box(body, e, pad);
        let curves = super::curved_overlaps(body, band, boxed);
        Self {
            pairs: (lines.iter())
                .map(|l| (l.edges, l.ends[0].mid(l.ends[1])))
                .chain(curves.iter().map(|c| (c.edges, c.at())))
                .collect(),
        }
    }

    /// **The next exchange that the material asks for** (module docs). `None` where
    /// every run that is answered holds the edges that its sheets make.
    pub(crate) fn exchange(&self, body: &Body<T>, band: Band) -> Option<Exchange> {
        (self.pairs.iter()).find_map(|&(pair, at)| self.exchange_at(body, pair, at, band))
    }

    fn exchange_at(
        &self,
        body: &Body<T>,
        pair: [EdgeKey; 2],
        at: Point3<T>,
        band: Band,
    ) -> Option<Exchange> {
        let first = edge_at(body, pair[0], at, band)?;
        let way = first.dir;
        let mut edges = vec![pair[0]];
        let mut sides = vec![side(body, first, way, at, band)?];
        sides.push(side(
            body,
            edge_at(body, pair[1], at, band)?,
            way,
            at,
            band,
        )?);
        edges.push(pair[1]);
        let apart = |w: &Wedge<T>, v: &Wedge<T>| {
            (v.probes().into_iter()).all(|ray| strictly_inside(w, ray, band) != Ok(true))
        };
        let [w, v] = [&sides[0].wedge, &sides[1].wedge];
        if apart(w, v) && apart(v, w) {
            return None;
        }
        // Every other edge that passes the point on the same run.
        for &(other, _) in &self.pairs {
            let of_pair = |e: &EdgeKey| pair.contains(e);
            let [x, y] = other;
            let e = match (of_pair(&x), of_pair(&y)) {
                (true, false) => y,
                (false, true) => x,
                _ => continue,
            };
            if edges.contains(&e) {
                continue;
            }
            match place(body, e, at, band).ok()? {
                None => continue,
                Some(Place::AtAnEnd) => return None,
                Some(Place::Inside(_)) => {}
            }
            sides.push(side(body, edge_at(body, e, at, band)?, way, at, band)?);
            edges.push(e);
        }
        (paired(&sides, way, at, band)?.into_iter().enumerate())
            .find(|&(i, j)| i != j && end_together(body, [edges[i], edges[j]], band))
            .map(|(i, j)| Exchange {
                halves: [sides[i].ends_on, sides[j].ends_on],
                run: edges,
            })
    }
}

/// Whether two edges on one run span one stretch of it: each ends where the
/// other does. `false` too where that is not read.
fn end_together<T: geom::StoresFoot>(body: &Body<T>, [a, b]: [EdgeKey; 2], band: Band) -> bool {
    let ends_on = |edge, other| {
        body.edge_vertices(other).is_some_and(|(from, to)| {
            [from, to].into_iter().all(|end| {
                crate::readback::vertex_point(body, end)
                    .is_ok_and(|p| matches!(place(body, edge, p, band), Ok(Some(Place::AtAnEnd))))
            })
        })
    };
    ends_on(a, b) && ends_on(b, a)
}

/// **For each side, the one whose wedge ends where the material that begins
/// on it does**: the sector between the two holds no other sheet. `None` where
/// the sheets do not begin and end by turns, or a turn is not read.
fn paired<T: geom_core::Decide>(
    sides: &[Side<T>],
    way: geom_core::Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Option<Vec<usize>> {
    let mut out: Vec<usize> = Vec::new();
    for (i, begins) in sides.iter().enumerate() {
        let mut next = None;
        for (j, ends) in sides.iter().enumerate() {
            let Some(sector) = sector(begins, ends, way, at, band) else {
                continue;
            };
            let mut clear = true;
            for (k, other) in sides.iter().enumerate() {
                let rays = [
                    (k != i).then(|| other.wedge.next_ray()),
                    (k != j).then(|| other.wedge.own_ray()),
                ];
                for ray in rays.into_iter().flatten() {
                    clear &= !strictly_inside(&sector, ray, band).ok()?;
                }
            }
            if clear && next.replace(j).is_some() {
                return None;
            }
        }
        let next = next?;
        if out.contains(&next) {
            return None;
        }
        out.push(next);
    }
    Some(out)
}

/// The sector from the sheet where `begins`' material begins to the one where
/// `ends`' ends; `None` where the two are one ray, or its turn is not read.
fn sector<T: geom_core::Decide>(
    begins: &Side<T>,
    ends: &Side<T>,
    way: geom_core::Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Option<Wedge<T>> {
    let (next, own) = (begins.wedge.next_ray(), ends.wedge.own_ray());
    let sheet = |run| EdgeReach::of_sheet(at, run);
    let arm = if begins.straight && ends.straight {
        sector_shape::CornerArm::of(sheet(own.run), sheet(next.run))
    } else {
        sector_shape::CornerArm::of_one(begins.reach)
    };
    let rays = (UnitVec3::along(own.dir), UnitVec3::along(next.dir));
    let shape = sector_shape::edge_wedge_shape(rays, arm, way, band).ok()?;
    let (unit_own, unit_next) = (shape.unit_own.get(), shape.unit_next.get());
    Some(Wedge {
        axis: way,
        own: unit_own,
        next: unit_next,
        inside: shape
            .bisector
            .map_or_else(|| (unit_own + unit_next).normalize(), UnitVec3::get),
        own_run: own.run,
        next_run: next.run,
    })
}

/// `edge` as [`wedge`] reads it at its point `at`; `None` where it does not
/// pass the point inside, or does not read.
fn edge_at<T: geom::StoresFoot>(
    body: &Body<T>,
    edge: EdgeKey,
    at: Point3<T>,
    band: Band,
) -> Option<EdgeAt<T>> {
    if edge_is_line(body, edge) {
        return Some(line_edge_at(body, &edge_geo(body, edge)?, at));
    }
    match place(body, edge, at, band) {
        Ok(Some(Place::Inside(t))) => curved_edge_at(body, edge, t).ok(),
        _ => None,
    }
}

/// `edge`'s side of the run that goes `way`, read at `at`.
fn side<T: geom_core::Decide>(
    body: &Body<T>,
    edge: EdgeAt<T>,
    way: geom_core::Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Option<Side<T>> {
    let halves = body.get_edge(edge.key)?;
    // The two run along one line or curve, so the cosine is one or minus one.
    let with = geom_core::structure_ascends(T::zero(), edge.dir.dot(way));
    let (ends_on, edge) = if with {
        (halves.he_plus, edge)
    } else {
        let [plus, minus] = edge.charts;
        let turned = EdgeAt {
            f_plus: edge.f_minus,
            f_minus: edge.f_plus,
            dir: -edge.dir,
            charts: [minus, plus],
            ..edge
        };
        (halves.he_minus, turned)
    };
    let reach =
        (body.edge(edge.key)).and_then(|e| crate::cover::departure_reach(body, e, edge.from))?;
    Some(Side {
        ends_on,
        wedge: wedge(body, &edge, at, band).ok()?,
        reach,
        straight: edge.straight,
    })
}

/// Where `edge` passes `point`, on the parameter that [`curved_edge_at`]
/// takes; `None` where it does not.
///
/// # Errors
///
/// The edge has no curve, or the reading is in band.
fn place<T: geom::StoresFoot>(
    body: &Body<T>,
    edge: EdgeKey,
    point: Point3<T>,
    band: Band,
) -> Result<Option<Place<T>>, ()> {
    let curve = (body.edge(edge)).and_then(|e| e.certified()).ok_or(())?;
    let read = crate::straight_edge::carrier_read(body, edge, curve);
    let (t0, t1) = read.params;
    let span = Span::new(&read.curve, (t0, t1));
    match span.contact(point, geom::mid_param(t0, t1), band) {
        Ok(Some(Hit::On { t, .. })) => Ok(Some(Place::Inside(t))),
        Ok(Some(Hit::End(_))) => Ok(Some(Place::AtAnEnd)),
        Ok(None) => Ok(None),
        Err(_) => Err(()),
    }
}
