//! **Whether two edges' sheets keep apart all along the run they share**:
//! what a side reading at points of the run
//! ([`super::curved_overlap_sides`]) owes where a face beside it is a
//! spline's, whose sheet turns along the edge.
//!
//! Two material wedges about one curve change from disjoint to
//! overlapping only where a sheet of the one meets a sheet of the other.
//! So wedges read disjoint at a point of the run are disjoint all along it
//! where no such pair meets, and that is proved here on enclosures: each
//! edge is cut into pieces, and over a piece its position and its faces' normals are
//! enclosed ([`Edge::over`]). The band has no part in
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
//! stands at most that far from the position it is paired by, and once more
//! where an image passes its chart's open end by a rounding and is cut to it.
//! Two sheets at one point of the run are at most five times it apart: the
//! run's own slack and two for each image, inside the reach that pieces are
//! paired within.
//!
//! An image is a path in its chart's cover, and past the seam of a closed chart
//! it is read on the net that it stands for there. A piece that meets the seam
//! has the normals of both sides, as one that meets a crease has. Past an open
//! end the net has only its extension, which is no part of the face, and a piece
//! there is shown apart from nothing ([`geom_brep::window_in_domain`]).
//!
//! **What parts two sheets** is their faces' normals, `m` and `n`, and an axis
//! `x` near the way that the run goes. A plane square to `x` cuts each face in a
//! ray `±m × x`, and two such rays lie along each other only where the turn
//! `(m × n)·x` is zero and `m·n` has the sign that lies them one way
//! ([`Piece::sheets_apart`]). So where neither happens the order of the wedges
//! is the one that the points read. No axis is the run's own direction, which
//! a fitted spline does not certify, and none has to be: what is owed is that
//! it stands near it, and that two that are read at one place agree.
//!
//! **What an axis is** ([`Edge::axis`]). The chord of a stretch of one of the two
//! edges, whose carrier's slope stays all over the stretch within [`CONE`] of
//! it. A fitted carrier is certified by its place, so its stretch
//! is also to be long against what the band lets it stray by ([`STRETCH`]):
//! any curve that is within that of it goes the axis's way over the
//! stretch, to within a quarter. A shorter piece has the axis of the stretch
//! that it is cut from, and one that lies in none is shown apart from nothing.
//!
//! Two pieces that share a place of the edge can have two axes. Both are
//! within [`CONE`] of the one slope there, and so within twice it of each
//! other. A turn is read only where it has one sign about every direction that
//! near to its axis, and a facing only where it is one about each
//! (`crates/topo/src/link/README.md`, "The sheets of a run"). So what one piece
//! reads on one side of the place, the next reads on the other.
//!
//! A sign of the turn alone would not do: an axis that lies nearly across the
//! run, as the product of two normals can where they are nearly one, weighs
//! what the normals lean along the run by and not the turn, and keeps its sign
//! where the sheets cross.
//!
//! The axis is of one edge all along the run, the two running together, and
//! whether they run one way along it is one fact of the whole run, and the
//! caller's.
//!
//! **Which sheets are compared.** Those of which one at least is a spline
//! face's. Two sheets of analytic faces are read at the points alone, as
//! they are on a run with no spline beside it.

use geom::{Curve3, Surface};
use geom_brep::{ChartWindow, FaceSense, OutwardNormal};
use geom_core::scalar_map::Reads as _;
use geom_core::spline::SpanLocate as _;
use geom_core::{Band, Bounds as _, CertifiedBounds, Interval, Point3, Real, Vec3};

use super::WedgeRefusal;
use super::ground::{beside_a_spline, is_fitted};
use crate::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey};
use crate::link::{CurvedUnread, TouchUnread};

/// The most pairs of pieces one run has its sheets compared on, where the
/// proof gives up: a pair that stands elsewhere is dropped uncounted. A run
/// not proved within it is refused and never answered by the points. It says
/// nothing of the two sheets, which may be sound and near each other.
// work-bound: cap — the two edges' sides are not read: `ValidationError::CoincidentWedgesOverlapUndecided`, for `CurvedUnread::SheetsNotShownApart`
const MOST_PAIRS: usize = 4096;

/// The sine of the most that an edge's slope stands off its axis by, over the
/// stretch that the axis is of.
const CONE: f64 = 0.125;

/// The least that a stretch of a fitted edge is long, for its slope to be an
/// axis, in the band's zeros. The run's other edge is within one of it, and
/// each face's own end within one of its edge: a curve no more than two off it
/// goes at most `asin(4/16)` off its way over the stretch.
const STRETCH: f64 = 16.0;

/// How often a stretch is cut in half to enclose its slopes, where an axis is
/// asked for. An enclosure over a long one is wider than its slopes are.
// work-bound: cap — the stretch has no axis, and its halves are asked: `CurvedUnread::SheetsNotShownApart` where none has one
const CUTS: u32 = 6;

/// The least cosine that a turn's product has with the axis: past
/// `sin(2·asin CONE)`, which is under it, so that the product has one sign
/// about every axis read at one place.
const TURN: f64 = 0.25;

/// The most cosine that a normal has with the axis, where its facing is read:
/// 60°, which leaves it past 45° of every axis read at one place.
const LEAN: f64 = 0.5;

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
    let new: Result<_, WedgeRefusal> = T::certified(RunApart {
        body,
        a,
        b,
        run,
        band,
        most: MOST_PAIRS,
    });
    let way = match run {
        Run::Together => super::run_sheets_old::Run::Together,
        Run::Opposed => super::run_sheets_old::Run::Opposed,
    };
    let old = super::run_sheets_old::keep_apart(body, (a, b), way, band);
    println!("RUNS old {} new {}", old.is_ok(), new.is_ok());
    assert!(old.is_err() || new.is_ok(), "LOST RUN {a:?} {b:?}");
    new?;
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
    (run, band): (Run, Band),
) -> Result<bool, TouchUnread> {
    let (ea, eb) = (Edge::of(body, a, band)?, Edge::of(body, b, band)?);
    let axis = ea.axis(ta, band).or_else(|| ea.axis(ea.params, band));
    Ok(axis.is_some_and(|x| ea.over(ta).sheets_apart(&eb.over(tb), run, x)))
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
        let ea = Edge::of(body, a, band).map_err(of(a))?;
        let eb = Edge::of(body, b, band).map_err(of(b))?;
        // The axis is the first's: one whose slope is certified, if either is.
        let (ea, eb) = if is_fitted(&ea.carrier) {
            (eb, ea)
        } else {
            (ea, eb)
        };
        let halves = |edge: &Edge, (lo, hi): (f64, f64)| {
            let mid = geom::mid_param(lo, hi);
            [(lo, mid), (mid, hi)].map(|t| (t, edge.over(t)))
        };
        let mut stack = vec![(
            (ea.params, ea.over(ea.params)),
            (eb.params, eb.over(eb.params)),
            None,
        )];
        let mut read = 0_usize;
        while let Some(((ta, pa), (tb, pb), axis)) = stack.pop() {
            if pa.elsewhere(&pb, band) {
                continue;
            }
            read += 1;
            if read > most {
                return Err(of(a)(TouchUnread::Curved(
                    CurvedUnread::SheetsNotShownApart,
                )));
            }
            let axis = axis.or_else(|| ea.axis(ta, band));
            if axis.is_some_and(|x| pa.sheets_apart(&pb, run, x)) {
                continue;
            }
            for ha in halves(&ea, ta) {
                for hb in halves(&eb, tb) {
                    stack.push((ha, hb, axis));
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
    Spline(Box<OnChart>),
    Analytic(Box<Surface<Interval>>),
}

/// A spline face's chart, and the edge's image on it.
struct OnChart {
    chart: geom::NurbsSurface<Interval>,
    image: geom_brep::Pcurve<Interval>,
    /// The box of the image over the whole edge.
    whole: ChartWindow<Interval>,
}

impl OnChart {
    /// The chart's `S_u × S_v` over the piece `t` of the edge. The image is a
    /// path in the chart's cover, so it is read on the net it stands for there,
    /// on both sides of a seam that the piece meets
    /// ([`geom_brep::window_in_domain`]). `None` where the image leaves the
    /// chart: past an open channel's end the net has only its extension,
    /// which is no part of the face.
    fn across(&self, t: Interval, band: Band) -> Option<Vec3<Interval>> {
        let uv = self.image.eval(t);
        let w = &self.whole;
        // The piece's box, and no more of it than the whole edge's holds.
        let window = ChartWindow {
            u_min: point(uv.x.ends()?.lo()).max(w.u_min),
            u_max: point(uv.x.ends()?.hi()).min(w.u_max),
            v_min: point(uv.y.ends()?.lo()).max(w.v_min),
            v_max: point(uv.y.ends()?.hi()).min(w.v_max),
        };
        geom_brep::window_in_domain(&self.chart, &window, band)?
            .into_iter()
            .map(|w| {
                let u = w.u_min.enclosure_hull(w.u_max);
                let v = w.v_min.enclosure_hull(w.v_max);
                let jet = self.chart.ders(u, v);
                jet.du.cross(jet.dv)
            })
            .reduce(|a, b| {
                Vec3::new(
                    a.x.enclosure_hull(b.x),
                    a.y.enclosure_hull(b.y),
                    a.z.enclosure_hull(b.z),
                )
            })
    }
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
    /// length turns with the piece, and dividing by it widens the box. One that
    /// is not read ([`OnChart::across`]) is no number, and certifies nothing.
    fn normal(&self, t: Interval, at: Point3<Interval>, band: Band) -> Vec3<Interval> {
        match &self.sheet {
            Sheet::Analytic(surface) => {
                geom_brep::implicit_outward_normal(surface, self.sense, at).vec()
            }
            Sheet::Spline(on) => {
                let across = on.across(t, band).unwrap_or_else(|| {
                    let none = point(f64::NAN);
                    Vec3::new(none, none, none)
                });
                OutwardNormal::from_chart(across, self.sense).vec()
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
    /// The band that an image is read in its chart's cover by.
    band: Band,
}

impl Edge {
    /// # Errors
    ///
    /// As [`keep_apart`]'s, but the proof's.
    fn of<T: CertifiedBounds>(
        body: &Body<T>,
        edge: EdgeKey,
        band: Band,
    ) -> Result<Self, TouchUnread> {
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
                    let image = image.ok_or(unreadable)?;
                    let whole = image.chart_box(point(first.lo()), point(last.hi()));
                    Sheet::Spline(Box::new(OnChart {
                        chart: chart.read_brackets(),
                        image,
                        whole,
                    }))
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
            band,
        })
    }

    /// The edge over the piece `(lo, hi)` of its parameters.
    fn over(&self, (lo, hi): (f64, f64)) -> Piece {
        let t = Interval::from_bounds(lo, hi);
        let at = self.carrier.eval(t);
        let sheets = self.sides.each_ref().map(|side| Sheeted {
            normal: side.normal(t, at, self.band),
            along: side.along,
            turns: side.turns(),
        });
        Piece { at, sheets }
    }

    /// **An axis for the edge over the stretch `(lo, hi)`** of its parameters
    /// (module docs): its chord. `None` where its slopes over the stretch are not
    /// shown to stand within [`CONE`] of that, or the carrier is a fitted one and
    /// the chord no longer than [`STRETCH`].
    fn axis(&self, (lo, hi): (f64, f64), band: Band) -> Option<Vec3<Interval>> {
        let [from, to] = [lo, hi].map(|t| self.carrier.eval(point(t)));
        let chord = to - from;
        let least = point(STRETCH * band.zero()).powi(2);
        if is_fitted(&self.carrier) && !positive(chord.norm_squared() - least) {
            return None;
        }
        let middle = |x: Interval| {
            let e = x.ends()?;
            Some(point(geom::mid_param(e.lo(), e.hi())))
        };
        let axis = Vec3::new(middle(chord.x)?, middle(chord.y)?, middle(chord.z)?);
        self.keeps_to(axis, (lo, hi), CUTS).then_some(axis)
    }

    /// Whether every slope of the carrier over `(lo, hi)` is shown to stand
    /// within [`CONE`] of `axis`, the stretch cut in half up to `cuts` times over.
    fn keeps_to(&self, axis: Vec3<Interval>, (lo, hi): (f64, f64), cuts: u32) -> bool {
        let slope = self.carrier.deriv(Interval::from_bounds(lo, hi));
        let along = slope.dot(axis);
        let within = point(CONE).powi(2) * along.powi(2) - slope.cross(axis).norm_squared();
        // `sin ≤ CONE·cos` is no more than `sin ≤ CONE`.
        if positive(along) && positive(within) {
            return true;
        }
        let mid = geom::mid_param(lo, hi);
        cuts > 0
            && self.keeps_to(axis, (lo, mid), cuts - 1)
            && self.keeps_to(axis, (mid, hi), cuts - 1)
    }
}

/// A piece of an edge: a box about its points, and each of its two faces'
/// sheets over it.
#[derive(Clone, Copy)]
struct Piece {
    at: Point3<Interval>,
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

/// The one number `x`.
fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// Whether `x` is certified and more than zero.
fn positive(x: Interval) -> bool {
    x.ends().is_some_and(|e| e.lo() > 0.0)
}

impl Piece {
    /// Whether the two pieces stand farther apart than the band's outer end,
    /// and than the slack two sheets at one point of the run have (module
    /// docs), so that no point of one is a point of the run on the other.
    fn elsewhere(&self, other: &Self, band: Band) -> bool {
        let reach = band.escalate().max(5.0 * band.zero());
        let d = other.at - self.at;
        [d.x, d.y, d.z].iter().any(|gap| {
            gap.ends()
                .is_some_and(|e| e.lo() > reach || e.hi() < -reach)
        })
    }

    /// Whether every sheet of this piece keeps apart from every sheet of
    /// the other, over the pairs with a spline's in them: the turn from the
    /// one normal to the other has a sign about `axis` and every direction near
    /// it, or the sheets face away from each other, as where one solid's
    /// face runs on smoothly into the other's across the edge.
    ///
    /// The turn about a direction is the normals' cross product's component
    /// along it. The product's components across the run say nothing: they are
    /// zero only where the two edges run exactly parallel, and where they do
    /// not they keep a sign past the place that the sheets cross.
    fn sheets_apart(&self, other: &Self, run: Run, axis: Vec3<Interval>) -> bool {
        let square = |x: f64| point(x).powi(2);
        let long = axis.norm_squared();
        // Whether the normal stands across the axis, to within `LEAN`.
        let across = |m: Vec3<Interval>| {
            positive(square(LEAN) * m.norm_squared() * long - m.dot(axis).powi(2))
        };
        self.sheets.iter().all(|a| {
            other.sheets.iter().all(|b| {
                if !(a.turns || b.turns) {
                    return true;
                }
                let product = a.normal.cross(b.normal);
                let turn = product.dot(axis);
                // `cos² > TURN²`, by the sine that the product leaves.
                let left = product.cross(axis).norm_squared() * square(TURN);
                if positive(turn.powi(2) * (Interval::one() - square(TURN)) - left) {
                    return true;
                }
                let facing = a.normal.dot(b.normal);
                // Whether the two halves walk the run one way.
                let together = (a.along == b.along) == (run == Run::Together);
                positive(if together { -facing } else { facing })
                    && across(a.normal)
                    && across(b.normal)
            })
        })
    }
}

#[cfg(test)]
#[allow(warnings, clippy::all)]
#[path = "run_probe.rs"]
mod probe;
