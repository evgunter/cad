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
//! its faces' normals are enclosed ([`Edge::over`]). The band has no part in
//! the proof: sheets shown apart are apart, and which side a wedge is on,
//! where the band does decide, is the points' reading.
//!
//! **Which pieces are compared.** Every piece of the one edge with every
//! piece of the other, but those whose boxes stand farther apart than the
//! band reaches ([`Piece::elsewhere`]).
//! No parameter of one edge is carried to the other, so two copies of one
//! curve that store different parameters are never read at two different
//! places.
//!
//! **Where a spline's normal is read.** At the edge's image, at the
//! parameter that the piece's position is read at. The two run in step: a
//! stored image is certified against its edge's carrier at one parameter,
//! over the whole span, to within the band's zero
//! ([`geom_brep::EnvelopeStatement`]'s `sup |S(P(t)) − C(t)|`). So the normal
//! stands at most that far from the position it is paired by, and two
//! sheets at one point of the run at most three times it apart: the run's
//! own slack and one for each image, inside the reach that pieces are
//! paired within.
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
use crate::link::{CurvedUnread, TouchUnread};

/// The most pairs of pieces one run has its sheets compared on, where the
/// proof gives up: a pair that stands elsewhere is dropped uncounted. A run
/// not proved within it is refused and never answered by the points. It says
/// nothing of the two sheets, which may be sound and near each other.
// work-bound: cap — the two edges' sides are not read: `ValidationError::CoincidentWedgesOverlapUndecided`, for `CurvedUnread::SheetsNotShownApart`
const MOST_PAIRS: usize = 4096;

/// **That no sheet of `a` meets a sheet of `b` where the two edges run
/// together**, over the pairs with a spline face's sheet in them (module
/// docs); nothing to prove where neither edge has one. A certifying scalar
/// proves it, and a dual's answer is its base build's (`geom-core` README,
/// DL5.3).
///
/// # Errors
///
/// [`CurvedUnread::SheetsNotShownApart`] on `a`, where the proof is not made
/// within [`MOST_PAIRS`]: two sheets meet, or nearly, or an enclosure does
/// not certify. [`TouchUnread::Corrupt`] on an edge a link of which does not
/// resolve, and [`CurvedUnread::Unreadable`] on one with no certified curve,
/// a span no `f64` holds, or a spline face with no image of it.
pub(super) fn keep_apart<T: Real>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    band: Band,
) -> Result<(), WedgeRefusal> {
    T::certified(RunApart { body, a, b, band })?;
    Ok(())
}

/// [`keep_apart`]'s half.
struct RunApart<'a, T: Real> {
    body: &'a Body<T>,
    a: EdgeKey,
    b: EdgeKey,
    band: Band,
}

impl<T: Real> geom_core::CertifyHalf<T> for RunApart<'_, T> {
    type Record = ();
    type Finding = WedgeRefusal;

    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half (geom-core README DL5.3): the
    // clause on CertifyHalf::run, which makes a half no function at a dual; reads no bracket
    fn run(self) -> Result<(), WedgeRefusal>
    where
        T: geom_core::Certifies + CertifiedBounds,
    {
        let Self { body, a, b, band } = self;
        let of = |edge| move |why| WedgeRefusal::Unread(edge, why);
        if !beside_a_spline(body, a).map_err(of(a))? && !beside_a_spline(body, b).map_err(of(b))? {
            return Ok(());
        }
        let ea = Edge::of(body, a).map_err(of(a))?;
        let eb = Edge::of(body, b).map_err(of(b))?;
        let halves = |edge: &Edge, (lo, hi): (f64, f64)| {
            let mid = geom::mid_param(lo, hi);
            [(lo, mid), (mid, hi)].map(|t| (t, edge.over(t)))
        };
        let mut stack = vec![(
            (ea.params, ea.over(ea.params)),
            (eb.params, eb.over(eb.params)),
        )];
        let mut read = 0_usize;
        while let Some(((ta, pa), (tb, pb))) = stack.pop() {
            if pa.elsewhere(&pb, band) {
                continue;
            }
            read += 1;
            if read > MOST_PAIRS {
                return Err(of(a)(TouchUnread::Curved(
                    CurvedUnread::SheetsNotShownApart,
                )));
            }
            if pa.sheets_apart(&pb) {
                continue;
            }
            for ha in halves(&ea, ta) {
                for hb in halves(&eb, tb) {
                    stack.push((ha, hb));
                }
            }
        }
        Ok(())
    }
}

/// Whether a face beside `edge` is a spline's.
fn beside_a_spline<T: Real>(body: &Body<T>, edge: EdgeKey) -> Result<bool, TouchUnread> {
    let sides = crate::readback::edge_sides(body, edge).map_err(|_| TouchUnread::Corrupt)?;
    let (plus, minus) = sides.faces();
    let spline = |face: FaceKey| {
        let surface = body.face(face).and_then(|f| f.surface().ok());
        surface
            .map(|s| s.spline_chart().is_some())
            .ok_or(TouchUnread::Corrupt)
    };
    Ok(spline(plus)? || spline(minus)?)
}

/// What a face's normal beside an edge is read off, its numbers' brackets
/// read as intervals: a spline's on the edge's image, any other's at the
/// edge's points.
enum Sheet {
    Spline(
        Box<geom::NurbsSurface<Interval>>,
        Box<geom_brep::Pcurve<Interval>>,
    ),
    Analytic(Box<Surface<Interval>>),
}

/// One face beside an edge: its sheet, its sense, and whether its half walks
/// along the edge.
struct Side {
    sheet: Sheet,
    sense: FaceSense,
    along: bool,
}

impl Side {
    /// Whether the face is a spline's.
    fn turns(&self) -> bool {
        matches!(self.sheet, Sheet::Spline(..))
    }

    /// The face's outward normal, of any length, over the piece `t` of the
    /// edge, whose points lie in `at`. A spline's is not made unit: its
    /// length turns with the piece, and dividing by it widens the box.
    fn normal(&self, t: Interval, at: Point3<Interval>) -> Vec3<Interval> {
        match &self.sheet {
            Sheet::Analytic(surface) => {
                geom_brep::implicit_outward_normal(surface, self.sense, at).vec()
            }
            Sheet::Spline(chart, image) => {
                let uv = image.eval(t);
                OutwardNormal::from_chart(chart_normal(chart, uv.x, uv.y), self.sense).vec()
            }
        }
    }
}

/// **A spline chart's normal `S_u × S_v` over the box `u × v`.** The
/// product read on the box itself takes each factor's whole range against the
/// other's. Where the chart has one polynomial over the box, the mean value
/// form is read as well, the product at the box's middle and its derivative
/// over the box, whose slack is of second order, and each coordinate is held
/// to both.
fn chart_normal(chart: &geom::NurbsSurface<Interval>, u: Interval, v: Interval) -> Vec3<Interval> {
    let jet = chart.ders(u, v);
    let whole = jet.du.cross(jet.dv);
    let smooth = |x: Interval, knots: &geom_core::spline::Knots<Interval>| {
        x.ends().is_some_and(|x| {
            knots.values().iter().all(|k| {
                k.ends()
                    .is_some_and(|k| k.hi() <= x.lo() || k.lo() >= x.hi())
            })
        })
    };
    if !(smooth(u, chart.knot_values_u()) && smooth(v, chart.knot_values_v())) {
        return whole;
    }
    let (Some(ue), Some(ve)) = (u.ends(), v.ends()) else {
        return whole;
    };
    let point = |e: geom_core::Ends| {
        let middle = geom::mid_param(e.lo(), e.hi());
        Interval::from_bounds(middle, middle)
    };
    let (um, vm) = (point(ue), point(ve));
    let middle = chart.ders(um, vm);
    let by_u = jet.duu.cross(jet.dv) + jet.du.cross(jet.duv);
    let by_v = jet.duv.cross(jet.dv) + jet.du.cross(jet.dvv);
    let about = middle.du.cross(middle.dv) + by_u * (u - um) + by_v * (v - vm);
    // What both enclosures hold, each certified; the box's own where the two
    // share nothing, which two enclosures of one number never do.
    let both = |a: Interval, b: Interval| match (a.ends(), b.ends()) {
        (Some(x), Some(y)) if x.lo().max(y.lo()) <= x.hi().min(y.hi()) => {
            Interval::from_bounds(x.lo().max(y.lo()), x.hi().min(y.hi()))
        }
        _ => a,
    };
    Vec3::new(
        both(whole.x, about.x),
        both(whole.y, about.y),
        both(whole.z, about.z),
    )
}

/// An edge and the two faces beside it, over the parameters it stores,
/// which its images run on.
struct Edge {
    carrier: Curve3<Interval>,
    params: (f64, f64),
    sides: [Side; 2],
}

impl Edge {
    /// # Errors
    ///
    /// As [`keep_apart`]'s, but the proof's.
    fn of<T: CertifiedBounds>(body: &Body<T>, edge: EdgeKey) -> Result<Self, TouchUnread> {
        let sides = crate::readback::edge_sides(body, edge).map_err(|_| TouchUnread::Corrupt)?;
        let unreadable = TouchUnread::Curved(CurvedUnread::Unreadable);
        let view = body.edge(edge).ok_or(TouchUnread::Corrupt)?;
        let (record, curve) = (view.record(), view.certified().ok_or(unreadable)?);
        let (t0, t1) = curve.params();
        let (Some(first), Some(last)) = (t0.ends(), t1.ends()) else {
            return Err(unreadable);
        };
        let side = |face: FaceKey, half: HalfEdgeKey, along: bool| {
            let face = body.face(face).ok_or(TouchUnread::Corrupt)?;
            let surface = face.surface().map_err(|_| TouchUnread::Corrupt)?;
            let sheet = match surface.spline_chart() {
                Some(chart) => {
                    let image = body
                        .pcurve(half)
                        .and_then(|row| row.pcurve().read_brackets());
                    Sheet::Spline(
                        Box::new(chart.read_brackets()),
                        Box::new(image.ok_or(unreadable)?),
                    )
                }
                None => Sheet::Analytic(Box::new(surface.read_brackets())),
            };
            Ok(Side {
                sheet,
                sense: face.sense(),
                along,
            })
        };
        let (plus, minus) = sides.faces();
        Ok(Self {
            carrier: curve.carrier().read_brackets(),
            params: (first.lo(), last.hi()),
            sides: [
                side(plus, record.he_plus, true)?,
                side(minus, record.he_minus, false)?,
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
            let walk = if side.along { along } else { -along };
            (side.normal(t, at).cross(walk), side.turns())
        });
        Piece { at, along, sheets }
    }
}

/// A piece of an edge: a box about its points, one about its tangent,
/// of any length, and each of its two faces' sheets over it, a direction of
/// any length, with whether the face is a spline's. A face with no normal
/// over the piece has a sheet that is not certified, which keeps apart from
/// none.
#[derive(Clone, Copy)]
struct Piece {
    at: Point3<Interval>,
    along: Vec3<Interval>,
    sheets: [(Vec3<Interval>, bool); 2],
}

impl Piece {
    /// Whether the two pieces stand farther apart than the band's outer end,
    /// and than the slack two sheets at one point of the run have (module
    /// docs), so that no point of one is a point of the run on the other.
    fn elsewhere(&self, other: &Self, band: Band) -> bool {
        let reach = band.escalate().max(3.0 * band.zero());
        let d = other.at - self.at;
        [d.x, d.y, d.z].iter().any(|gap| {
            gap.ends()
                .is_some_and(|e| e.lo() > reach || e.hi() < -reach)
        })
    }

    /// Whether every sheet of this piece keeps apart from every sheet of
    /// the other, over the pairs with a spline's in them: the turn from the
    /// one to the other has one sign about both edges' tangents, or they face
    /// away from each other, as where one solid's face runs on smoothly into
    /// the other's across the edge.
    ///
    /// The turn about a direction is their cross product's component along
    /// it. The run's direction is known to the two edges' tangents alone,
    /// which differ by what the band lets two edges of one run differ by, so
    /// it is asked about both: one sign about each is that sign about every
    /// direction between them. The product's components across the run say
    /// nothing. They are zero only where the two edges run exactly parallel,
    /// and where they do not they keep a sign past the place that the sheets
    /// cross.
    fn sheets_apart(&self, other: &Self) -> bool {
        self.sheets.iter().all(|&(a, turns)| {
            other.sheets.iter().all(|&(b, also)| {
                let turn = a.cross(b);
                // Positive where the turn is of one sign about the two
                // tangents, taken to run one way.
                let one_sign =
                    turn.dot(self.along) * turn.dot(other.along) * self.along.dot(other.along);
                !(turns || also)
                    || one_sign.ends().is_some_and(|e| e.lo() > 0.0)
                    || a.dot(b).ends().is_some_and(|e| e.hi() < 0.0)
            })
        })
    }
}
