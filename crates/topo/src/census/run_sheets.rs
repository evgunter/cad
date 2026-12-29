//! **Whether two edges' sheets keep apart all along the run they share**:
//! what a side reading at points of the run
//! ([`super::curved_overlap_sides`]) owes where a face beside it is a
//! spline's, whose sheet turns along the edge.
//!
//! Two material wedges about one curve change from disjoint to
//! overlapping only where a sheet of the one meets a sheet of the other.
//! So wedges read disjoint at a point of the run are disjoint all along it
//! where no such pair meets, and that is proved here on enclosures: each
//! edge is cut into pieces, and over a piece its position, the direction it runs in and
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
//! **What parts two sheets** is their faces' normals, `m` and `n`, and the
//! direction `τ` that the run has. The two lie in one half-plane about `τ` only
//! where the turn `(m × n)·τ` is zero and `m·n` has the sign that lies them one
//! way ([`Piece::sheets_apart`]). So where the turn is never zero but on
//! sheets that face apart, the order of the wedges about `τ` is the one that
//! the points read. `τ` is one edge's all along the run ([`Edge::about`]):
//! the two edges' differ by what the band lets two edges of one run differ
//! by, and the order about either is the run's. A fitted spline's slope is
//! certified nowhere (`crates/topo/src/link/README.md`, "A spline edge's
//! direction"), so such an edge's is its two faces', `m₁ × m₂`
//! ([`Edge::along`]). Whether the two edges run one way along the run is one
//! fact of the whole run, and the caller's.
//!
//! **Which sheets are compared.** Those of which one at least is a spline
//! face's. Two sheets of analytic faces are read at the points alone, as
//! they are on a run with no spline beside it.

use geom::{Curve3, Surface};
use geom_brep::{FaceSense, OutwardNormal};
use geom_core::scalar_map::Reads as _;
use geom_core::{Band, Bounds as _, CertifiedBounds, Interval, Point3, Real, Vec3};

use super::WedgeRefusal;
use super::ground::beside_a_spline;
use crate::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey};
use crate::link::{CurvedUnread, TouchUnread};

/// The most pairs of pieces one run has its sheets compared on, where the
/// proof gives up: a pair that stands elsewhere is dropped uncounted. A run
/// not proved within it is refused and never answered by the points. It says
/// nothing of the two sheets, which may be sound and near each other.
// work-bound: cap — the two edges' sides are not read: `ValidationError::CoincidentWedgesOverlapUndecided`, for `CurvedUnread::SheetsNotShownApart`
const MOST_PAIRS: usize = 4096;

/// Which way two edges' carriers run along a run they share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Run {
    /// Both one way.
    Together,
    /// Each against the other.
    Opposed,
}

impl Run {
    /// How two that run along `a` and `b` at one point of it do; `None` where
    /// the two directions' product tells neither.
    pub(super) fn of<T: geom_core::Decide>(a: Vec3<T>, b: Vec3<T>) -> Option<Self> {
        let product = a.dot(b);
        if geom_core::structure_ascends(T::zero(), product) {
            Some(Self::Together)
        } else if geom_core::structure_ascends(product, T::zero()) {
            Some(Self::Opposed)
        } else {
            None
        }
    }
}

/// Whether [`keep_apart`] has anything to prove of the two edges: a spline
/// face beside one of them.
///
/// # Errors
///
/// [`beside_a_spline`]'s, on its edge.
pub(super) fn owed<T: Real>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
) -> Result<bool, WedgeRefusal> {
    let of = |e| beside_a_spline(body, e).map_err(|why| WedgeRefusal::Unread(e, why));
    Ok(of(a)? || of(b)?)
}

/// **That no sheet of `a` meets a sheet of `b` where the two edges run
/// together**, `run` one way or not, over the pairs with a spline face's sheet
/// in them (module docs), which there are where it is [`owed`]. A certifying scalar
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
    run: Run,
    band: Band,
) -> Result<(), WedgeRefusal> {
    T::certified(RunApart {
        body,
        a,
        b,
        run,
        band,
        most: MOST_PAIRS,
    })?;
    Ok(())
}

/// [`keep_apart`] with `most` pairs to spend, for a row to ask what the proof
/// says where the bound would end it.
#[cfg(test)]
pub(super) fn keep_apart_within(
    body: &Body<f64>,
    (a, b): (EdgeKey, EdgeKey),
    run: Run,
    band: Band,
    most: usize,
) -> Result<(), WedgeRefusal> {
    <f64 as Real>::certified(RunApart {
        body,
        a,
        b,
        run,
        band,
        most,
    })?;
    Ok(())
}

/// Whether the sheets of `a` over one piece of its parameters are shown apart
/// from `b`'s over one of its own, for a row to ask at one place.
#[cfg(test)]
pub(super) fn apart_at(
    body: &Body<f64>,
    (a, ta): (EdgeKey, (f64, f64)),
    (b, tb): (EdgeKey, (f64, f64)),
    run: Run,
) -> Result<bool, TouchUnread> {
    let (ea, eb) = (Edge::of(body, a)?, Edge::of(body, b)?);
    let about = Edge::about(&ea, &eb);
    Ok(ea.over(ta).sheets_apart(&eb.over(tb), (run, about)))
}

/// Whose direction the turns along a run are read about, the one edge's or
/// the other's: one all along it ([`Edge::about`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum About {
    First,
    Second,
}

/// [`keep_apart`]'s half.
struct RunApart<'a, T: Real> {
    body: &'a Body<T>,
    a: EdgeKey,
    b: EdgeKey,
    run: Run,
    band: Band,
    most: usize,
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
        let Self {
            body,
            a,
            b,
            run,
            band,
            most,
        } = self;
        let of = |edge| move |why| WedgeRefusal::Unread(edge, why);
        let ea = Edge::of(body, a).map_err(of(a))?;
        let eb = Edge::of(body, b).map_err(of(b))?;
        let about = Edge::about(&ea, &eb);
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
            if read > most {
                return Err(of(a)(TouchUnread::Curved(
                    CurvedUnread::SheetsNotShownApart,
                )));
            }
            if pa.sheets_apart(&pb, (run, about)) {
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
                let jet = chart.ders(uv.x, uv.y);
                OutwardNormal::from_chart(jet.du.cross(jet.dv), self.sense).vec()
            }
        }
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
        let sheets = self.sides.each_ref().map(|side| Sheeted {
            normal: side.normal(t, at),
            along: side.along,
            turns: side.turns(),
        });
        let along = self.along(t, &sheets);
        Piece { at, along, sheets }
    }

    /// **The direction the edge runs in over `t`**, of any length and either
    /// sign: its carrier's, or, where that is a fitted spline, the one that
    /// both its faces' normals are square to. Where its two faces are one
    /// smooth sheet that is not certified, and shows nothing apart.
    fn along(&self, t: Interval, sheets: &[Sheeted; 2]) -> Vec3<Interval> {
        match self.carrier {
            Curve3::Nurbs(_) if sheets.is_empty() => sheets[0].normal,
            _ => self.carrier.deriv(t),
        }
    }

    /// Which of `a` and `b` says the run's direction the better: one whose
    /// carrier is no fitted spline, and of two that are, the one whose faces
    /// meet the more squarely at its middle. Any answer is sound, and the
    /// proof is made with one.
    fn about(a: &Self, b: &Self) -> About {
        let says = |edge: &Self| {
            if !matches!(edge.carrier, Curve3::Nurbs(_)) {
                return f64::INFINITY;
            }
            let mid = geom::mid_param(edge.params.0, edge.params.1);
            let [m, n] = edge.over((mid, mid)).sheets.map(|s| s.normal);
            let sine = m.cross(n).norm_squared() / (m.norm_squared() * n.norm_squared());
            sine.ends().map_or(0.0, |e| e.lo())
        };
        if says(b) > says(a) {
            About::Second
        } else {
            About::First
        }
    }
}

/// A piece of an edge: a box about its points, one about the direction it
/// runs in ([`Edge::along`]), of any length and either sign, and each of its
/// two faces' sheets over it.
#[derive(Clone, Copy)]
struct Piece {
    at: Point3<Interval>,
    along: Vec3<Interval>,
    sheets: [Sheeted; 2],
}

/// A face's sheet over a piece of its edge. A face with no normal over the
/// piece has one that is not certified, which keeps apart from none.
#[derive(Clone, Copy)]
struct Sheeted {
    /// The face's outward normal, of any length.
    normal: Vec3<Interval>,
    /// Whether its half walks along the edge: the sheet, the normal crossed
    /// with the half's direction, points into the face.
    along: bool,
    /// Whether the face is a spline's.
    turns: bool,
}

/// Whether `x` is certified and holds no zero.
fn clear_of_zero(x: Interval) -> bool {
    x.ends().is_some_and(|e| e.lo() > 0.0 || e.hi() < 0.0)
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
    /// one normal to the other has a sign about the run's direction, or the
    /// sheets face away from each other, as where one solid's face runs on
    /// smoothly into the other's across the edge.
    ///
    /// The turn about a direction is the normals' cross product's component
    /// along it. The product's components across the run say nothing: they are
    /// zero only where the two edges run exactly parallel, and where they do
    /// not they keep a sign past the place that the sheets cross.
    fn sheets_apart(&self, other: &Self, (run, about): (Run, About)) -> bool {
        let axis = match about {
            About::First => self.along,
            About::Second => other.along,
        };
        self.sheets.iter().all(|a| {
            other.sheets.iter().all(|b| {
                let _ = axis;
                let (sa, sb) = (a.normal.cross(self.along), b.normal.cross(other.along));
                let c = sa.cross(sb);
                let turn = c.dot(self.along) * c.dot(other.along) * self.along.dot(other.along);
                let turn = if turn.ends().is_some_and(|e| e.lo() > 0.0) {
                    turn
                } else {
                    turn - turn
                };
                let facing = a.normal.dot(b.normal);
                // Whether the two halves walk the run one way.
                let together = (a.along == b.along) == (run == Run::Together);
                !(a.turns || b.turns)
                    || clear_of_zero(turn)
                    || facing.ends().is_some_and(
                        |e| {
                            if together { e.hi() < 0.0 } else { e.lo() > 0.0 }
                        },
                    )
            })
        })
    }
}
