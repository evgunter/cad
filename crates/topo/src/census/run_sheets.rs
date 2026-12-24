//! **Whether two edges' sheets keep apart all along the run they share**:
//! what a side reading at points of the run
//! ([`super::curved_overlap_sides`]) owes where a face beside it is a
//! spline's, whose sheet turns along the edge.
//!
//! Two material wedges about one curve change from disjoint to
//! overlapping only where a sheet of the one meets a sheet of the other.
//! So wedges read disjoint at a point of the run are disjoint all along it
//! where no such pair meets, and that is proved here on enclosures: each
//! edge is cut into pieces, and over a piece its position, its tangent and
//! its faces' normals are enclosed ([`Edge::over`]).
//!
//! **Which pieces are compared.** Every piece of the one edge with every
//! piece of the other whose positions come within the band. No parameter of
//! one edge is carried to the other, so two copies of one curve that store
//! different parameters are never read at two different places.
//!
//! **Which sheets are compared.** Those of which one at least is a spline
//! face's. Two sheets of analytic faces are read at the points alone, as
//! they are on a run with no spline beside it.

use geom::{Curve3, Surface};
use geom_brep::{FaceSense, OutwardNormal};
use geom_core::scalar_map::Reads as _;
use geom_core::{Band, Bounds as _, CertifiedBounds, Interval, Point3, Real, Vec3};

use super::WedgeRefusal;
use crate::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey};
use crate::link::TouchUnread;

/// The most pairs of pieces one run is read on. It bounds what a run can
/// cost and says nothing of its shape: a run not proved within it is
/// refused, never answered by the points.
const MOST_PAIRS: usize = 4096;

/// **That no sheet of `a` meets a sheet of `b` where the two edges run
/// together**, over the pairs with a spline face's sheet in them (module
/// docs); nothing to prove where neither edge has one. A certifying scalar
/// proves it, and a dual's answer is its base build's (`geom-core` README,
/// DL5.3).
///
/// # Errors
///
/// [`TouchUnread::Curved`] on `a`, where the proof is not made within
/// [`MOST_PAIRS`]: two sheets meet, or nearly, or an enclosure does not
/// certify.
pub(super) fn keep_apart<T: Real>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    band: Band,
) -> Result<(), WedgeRefusal> {
    T::certified(Apart { body, a, b, band })?;
    Ok(())
}

/// [`keep_apart`]'s half.
struct Apart<'a, T: Real> {
    body: &'a Body<T>,
    a: EdgeKey,
    b: EdgeKey,
    band: Band,
}

impl<T: Real> geom_core::CertifyHalf<T> for Apart<'_, T> {
    type Record = ();
    type Finding = WedgeRefusal;

    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half (geom-core README DL5.3): the
    // clause on CertifyHalf::run, which makes a half no function at a dual; reads no bracket
    fn run(self) -> Result<(), WedgeRefusal>
    where
        T: geom_core::Certifies + CertifiedBounds,
    {
        let Self { body, a, b, band } = self;
        let unread = WedgeRefusal::Unread(a, TouchUnread::Curved(crate::CurvedUnread::Unreadable));
        let (Some(ea), Some(eb)) = (Edge::of(body, a), Edge::of(body, b)) else {
            return Err(unread);
        };
        if ![&ea, &eb].iter().any(|e| e.sides.iter().any(Side::turns)) {
            return Ok(());
        }
        let mut stack = vec![(ea.params, eb.params)];
        let mut read = 0_usize;
        while let Some((ta, tb)) = stack.pop() {
            read += 1;
            if read > MOST_PAIRS {
                return Err(unread);
            }
            let (pa, pb) = (ea.over(ta), eb.over(tb));
            if pa.elsewhere(&pb, band) || pa.sheets_apart(&pb) {
                continue;
            }
            let halves = |(lo, hi): (f64, f64)| {
                let mid = geom::mid_param(lo, hi);
                [(lo, mid), (mid, hi)]
            };
            for ha in halves(ta) {
                for hb in halves(tb) {
                    stack.push((ha, hb));
                }
            }
        }
        Ok(())
    }
}

/// One face beside an edge, its numbers' brackets read as intervals: the
/// face's surface and sense, which way its half walks the edge, and, on a
/// spline face, the edge's image on its chart.
struct Side {
    surface: Surface<Interval>,
    sense: FaceSense,
    walks: Interval,
    image: Option<geom_brep::Pcurve<Interval>>,
}

impl Side {
    /// Whether the face is a spline's.
    fn turns(&self) -> bool {
        self.surface.spline_chart().is_some()
    }

    /// The face's outward normal over the piece `t` of the edge, whose
    /// points lie in `at`: a spline's on the edge's image, any other's at
    /// the points.
    fn normal(&self, t: Interval, at: Point3<Interval>) -> Option<Vec3<Interval>> {
        let Some(chart) = self.surface.spline_chart() else {
            return Some(geom_brep::implicit_outward_normal(&self.surface, self.sense, at).vec());
        };
        let uv = self.image.as_ref()?.eval(t);
        let jet = chart.ders(
            within(uv.x, chart.knots_u_f64_interim().domain())?,
            within(uv.y, chart.knots_v_f64_interim().domain())?,
        );
        Some(OutwardNormal::from_chart(jet.du.cross(jet.dv).normalize(), self.sense).vec())
    }
}

/// An edge and the two faces beside it, over the parameters it stores,
/// which its images run on.
struct Edge {
    carrier: Curve3<Interval>,
    params: (f64, f64),
    sides: [Side; 2],
}

impl Edge {
    /// `None` where a link does not resolve, the edge has no certified
    /// curve or a span no `f64` holds, or a spline face beside it holds no
    /// image of it.
    fn of<T: CertifiedBounds>(body: &Body<T>, edge: EdgeKey) -> Option<Self> {
        let sides = crate::readback::edge_sides(body, edge).ok()?;
        let record = body.edges.get(edge)?;
        let curve = body.get_curve_geom(record.curve)?.certified()?;
        let (t0, t1) = curve.params();
        let side = |face: FaceKey, half: HalfEdgeKey, walks: f64| {
            let face = body.face(face)?;
            let surface = face.surface().ok()?.read_brackets();
            let image = match surface.spline_chart() {
                Some(_) => Some(body.pcurve(half)?.pcurve().read_brackets()?),
                None => None,
            };
            Some(Side {
                surface,
                sense: face.sense(),
                walks: Interval::from_f64(walks),
                image,
            })
        };
        let (plus, minus) = sides.faces();
        Some(Self {
            carrier: curve.carrier().read_brackets(),
            params: (t0.ends()?.lo(), t1.ends()?.hi()),
            sides: [
                side(plus, record.he_plus, 1.0)?,
                side(minus, record.he_minus, -1.0)?,
            ],
        })
    }

    /// The edge over the piece `(lo, hi)` of its parameters.
    fn over(&self, (lo, hi): (f64, f64)) -> Piece {
        let t = Interval::from_bounds(lo, hi);
        let at = self.carrier.eval(t);
        let along = self.carrier.deriv(t);
        // A face's sheet is its normal crossed with its half's direction,
        // which points into the face.
        let sheets = self.sides.each_ref().map(|side| {
            let into = side.normal(t, at)?.cross(along * side.walks);
            Some((into, side.turns()))
        });
        Piece { at, sheets }
    }
}

/// A piece of an edge: a box about its points, and each of its two faces'
/// sheets over it, a direction of any length, with whether the face is a
/// spline's; `None` where a face has no normal over the piece.
struct Piece {
    at: Point3<Interval>,
    sheets: [Option<(Vec3<Interval>, bool)>; 2],
}

/// The part of `x` in a chart's domain, which holds the image: outward
/// rounding alone puts a box past it. `None` where no part is.
fn within(x: Interval, (lo, hi): (f64, f64)) -> Option<Interval> {
    let x = x.ends()?;
    let (lo, hi) = (x.lo().max(lo), x.hi().min(hi));
    (lo <= hi).then(|| Interval::from_bounds(lo, hi))
}

/// Whether `x` is certified and holds no zero.
fn clear_of_zero(x: Interval) -> bool {
    x.ends().is_some_and(|e| e.lo() > 0.0 || e.hi() < 0.0)
}

impl Piece {
    /// Whether the two pieces stand farther apart than the band, so that no
    /// point of one is a point of the run on the other.
    fn elsewhere(&self, other: &Self, band: Band) -> bool {
        let d = other.at - self.at;
        [d.x, d.y, d.z].iter().any(|gap| {
            gap.ends()
                .is_some_and(|e| e.lo() > band.escalate() || e.hi() < -band.escalate())
        })
    }

    /// Whether every sheet of this piece keeps apart from every sheet of
    /// the other, over the pairs with a spline's in them: their cross
    /// product holds no zero, or they face away from each other.
    fn sheets_apart(&self, other: &Self) -> bool {
        self.sheets.iter().all(|a| {
            other.sheets.iter().all(|b| match (a, b) {
                (Some((_, false)), Some((_, false))) => true,
                (Some((a, _)), Some((b, _))) => {
                    let across = a.cross(*b);
                    [across.x, across.y, across.z]
                        .into_iter()
                        .any(clear_of_zero)
                        || a.dot(*b).ends().is_some_and(|e| e.hi() < 0.0)
                }
                _ => false,
            })
        })
    }
}
