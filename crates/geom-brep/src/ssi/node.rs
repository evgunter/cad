//! **`∇φ`'s zero read by the Krawczyk operator** (C5's critical points,
//! C2's node end): `φ = f∘S` for a NURBS wall `S` and an implicit
//! partner's form `f`, its gradient and Hessian enclosed over a box of
//! the wall's chart through the wall's jet over the box ([`jet`]). With
//! `m` the box's middle and `Y` the inverse of the Hessian's midpoint,
//! `K = m − Y·∇φ(m) + (I − Y·∇²φ(X))·(X − m)` holds every zero of `∇φ`
//! in `X`, and where `K` lies strictly inside `X` it holds one: the
//! zero exists, and every matrix in `∇²φ(X)` is invertible, so it is the
//! only one.
//! `m`, `∇φ(m)`, `∇²φ(X)` and `X − m` are one centred form
//! ([`AboutMiddle`]), which `φ` itself and its slope over a window are
//! also read through at second order
//! ([`super::enclose::ChartPhi::clear_of_zero`],
//! [`super::enclose::ChartPhi::partial`]).
//!
//! The regularity sweep decides its critical points by it
//! (`pair_section::spline_implicit::sweep::critical`), and limb 3 reads a
//! chain's end box by it ([`node_box`]): a chain ending at a node ends
//! in a box over which the claim is the node's own reading.

use std::borrow::Cow;

use crate::pair_section::spline_implicit::NurbsSectionRead;
use geom::SurfaceJet;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::{Apart, Magnitude, decide_apart, decide_magnitude_reported};
use geom_core::{
    Band, Bounds, CertifiedBounds, DistanceFloor, Ends, Indeterminate, Interval, Margin, Vec3,
};

use super::enclose::{Box3, JetOrder, NurbsBoxes, Seat, UvWindow};
use super::exhaust::UvRect;
use super::residual::{ImplicitForm, Turns};

/// The most times a box `K` does not fit is cut to `K ∩ X` and read
/// again (D9, a fixed rule).
///
/// Each route that spends it with the zero proved alone goes on from the box
/// it has:
/// - the regularity sweep takes nothing from the box ([`Isolated::Unsettled`]):
///   it halves the cell, and the point is placed from a smaller one;
/// - a point asked for by itself ([`decide`]) is placed at the centre of the
///   box the last round leaves, where that box decides it, and the carriers
///   that end there with it;
/// - a node at a side ([`located`]) and a tangency of two analytic surfaces
///   ([`super::crossing`]) are read over that box as it stands.
// work-bound: construction — the point is placed from the box reached, or from a smaller cell's
pub(crate) const KRAWCZYK_ROUNDS: u32 = 12;

/// The wall's chart as the node reading reads it: its jet over a closed
/// rectangle ([`NurbsBoxes::jet`]), off each span cell's Bernstein nets.
pub(crate) trait JetSource {
    /// [`NurbsBoxes::jet`].
    fn jet(&self, w: UvWindow, order: JetOrder) -> Option<SurfaceJet<Interval>>;

    /// [`NurbsBoxes::jet_carried`].
    fn jet_carried(&self, w: UvWindow, order: JetOrder) -> Option<SurfaceJet<Interval>>;

    /// Whether the wall's first partials are continuous inside `w`
    /// ([`NurbsBoxes::first_order_continuous_in`]).
    fn smooth_in(&self, w: UvWindow) -> bool;

    /// The frame the wall is read in over `w` against a partner that
    /// `turns`, and [`Self::jet`] of the wall written in it
    /// ([`NurbsBoxes::seated_at`]).
    fn seated_jet(
        &self,
        turns: Turns,
        w: UvWindow,
        order: JetOrder,
    ) -> (Seat, Option<SurfaceJet<Interval>>);

    /// [`Self::seated_jet`], read as [`Self::jet_carried`] reads.
    fn seated_jet_carried(
        &self,
        turns: Turns,
        w: UvWindow,
        order: JetOrder,
    ) -> (Seat, Option<SurfaceJet<Interval>>);
}

impl<T: CertifiedBounds> JetSource for NurbsBoxes<'_, T> {
    fn jet(&self, w: UvWindow, order: JetOrder) -> Option<SurfaceJet<Interval>> {
        NurbsBoxes::jet(self, w, order)
    }

    fn jet_carried(&self, w: UvWindow, order: JetOrder) -> Option<SurfaceJet<Interval>> {
        NurbsBoxes::jet_carried(self, w, order)
    }

    fn smooth_in(&self, w: UvWindow) -> bool {
        self.first_order_continuous_in(w)
    }

    fn seated_jet(
        &self,
        turns: Turns,
        w: UvWindow,
        order: JetOrder,
    ) -> (Seat, Option<SurfaceJet<Interval>>) {
        let (seat, boxes) = self.seated_at(turns, w);
        (seat, boxes.jet(w, order))
    }

    fn seated_jet_carried(
        &self,
        turns: Turns,
        w: UvWindow,
        order: JetOrder,
    ) -> (Seat, Option<SurfaceJet<Interval>>) {
        let (seat, boxes) = self.seated_at(turns, w);
        (seat, boxes.jet_carried(w, order))
    }
}

/// The wall's chart, read in interval arithmetic ([`JetSource`]).
pub(crate) type Jets<'a> = dyn JetSource + 'a;

/// **The wall carried past its sides** ([`NurbsBoxes::jet_carried`]):
/// where a chain's end stands on a side, the node it is at may stand past
/// it, and its distance is read here ([`located`]).
struct Carried<'a>(&'a Jets<'a>);

impl JetSource for Carried<'_> {
    fn jet(&self, w: UvWindow, order: JetOrder) -> Option<SurfaceJet<Interval>> {
        self.0.jet_carried(w, order)
    }

    fn jet_carried(&self, w: UvWindow, order: JetOrder) -> Option<SurfaceJet<Interval>> {
        self.0.jet_carried(w, order)
    }

    fn smooth_in(&self, w: UvWindow) -> bool {
        self.0.smooth_in(w)
    }

    fn seated_jet(
        &self,
        turns: Turns,
        w: UvWindow,
        order: JetOrder,
    ) -> (Seat, Option<SurfaceJet<Interval>>) {
        self.0.seated_jet_carried(turns, w, order)
    }

    fn seated_jet_carried(
        &self,
        turns: Turns,
        w: UvWindow,
        order: JetOrder,
    ) -> (Seat, Option<SurfaceJet<Interval>>) {
        self.0.seated_jet_carried(turns, w, order)
    }
}

/// The wall's jet over the closed box `(u, v)` to `order`
/// ([`NurbsBoxes::jet`]); every channel refused where it does not read,
/// and where either side of the box is not certified, so each reading
/// taken from it refuses.
pub(crate) fn jet(
    jets: &Jets<'_>,
    u: Interval,
    v: Interval,
    order: JetOrder,
) -> SurfaceJet<Interval> {
    window(u, v)
        .and_then(|w| jets.jet(w, order))
        .unwrap_or_else(refused)
}

/// **The wall's jet over the closed box `(u, v)` in the frame the partner
/// `phi` is read in there** ([`NurbsBoxes::seated_at`]), and the partner there:
/// against a curved partner the wall's coefficients are written in the
/// frame before they are boxed, so what is read of the two is a function of
/// their geometry; a plane's readings, and one at a point, take the world's
/// ([`ImplicitForm::seated_over`]).
pub(crate) fn seated_jet<'p>(
    jets: &Jets<'_>,
    phi: &'p ImplicitForm,
    (u, v): (Interval, Interval),
    order: JetOrder,
) -> (SurfaceJet<Interval>, Cow<'p, ImplicitForm>) {
    match window(u, v).and_then(|w| Some((phi.seated_over(w)?, w))) {
        Some((turns, w)) => {
            let (seat, jet) = jets.seated_jet(turns, w, order);
            (jet.unwrap_or_else(refused), Cow::Owned(phi.in_seat(&seat)))
        }
        None => (jet(jets, u, v, order), Cow::Borrowed(phi)),
    }
}

/// The closed box `(u, v)` as a window; `None` where either side is not
/// certified.
fn window(u: Interval, v: Interval) -> Option<UvWindow> {
    let (u, v) = u.ends().zip(v.ends())?;
    UvWindow::new(u.lo(), u.hi(), v.lo(), v.hi())
}

/// A jet nothing could be read for.
fn refused() -> SurfaceJet<Interval> {
    let r = Interval::refused();
    let v = Vec3::new(r, r, r);
    SurfaceJet {
        point: geom_core::Point3::new(r, r, r),
        du: v,
        dv: v,
        duu: v,
        duv: v,
        dvv: v,
    }
}

/// `∇φ` and `∇²φ` over the box `(u, v)`, and `φ` there as an enclosure
/// with a ceiling in metres on its distance from the partner.
pub(crate) struct Read {
    pub(crate) gradient: [Interval; 2],
    pub(crate) hessian: [[Interval; 2]; 2],
    pub(crate) value: Interval,
    pub(crate) ceiling: f64,
}

/// Reads `φ` of `phi` over the box `(u, v)` of the wall's chart, its
/// Hessian only at [`JetOrder::Second`] (refused below it, with the
/// gradient too at [`JetOrder::Point`]).
pub(crate) fn read(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    (u, v): (Interval, Interval),
    order: JetOrder,
) -> Read {
    let (jet, phi) = seated_jet(jets, phi, (u, v), order);
    let p = Vec3::new(jet.point.x, jet.point.y, jet.point.z);
    let q = phi.framed(crate::ssi::enclose::Box3 {
        x: p.x,
        y: p.y,
        z: p.z,
    });
    let value = phi.value(q);
    let ceiling = phi.ceiling_metres(value.ends().map_or(f64::NAN, Ends::mag), q);
    let (g, h) = (phi.frame_gradient(q), phi.frame_hessian(q));
    // Every vector in the frame `g` and `h` are written in.
    let framed = |d: Vec3<Interval>| phi.frame_vector(d);
    let (su, sv) = (framed(jet.du), framed(jet.dv));
    let (suu, suv, svv) = (framed(jet.duu), framed(jet.duv), framed(jet.dvv));
    let quad = |a: Vec3<Interval>, b: Vec3<Interval>| {
        let a = [a.x, a.y, a.z];
        let b = [b.x, b.y, b.z];
        let mut acc = Interval::point(0.0);
        for (i, row) in h.iter().enumerate() {
            for (j, e) in row.iter().enumerate() {
                acc = acc + a[i] * *e * b[j];
            }
        }
        acc
    };
    let huv = quad(su, sv) + g.dot(suv);
    Read {
        gradient: [g.dot(su), g.dot(sv)],
        hessian: [
            [quad(su, su) + g.dot(suu), huv],
            [huv, quad(sv, sv) + g.dot(svv)],
        ],
        value,
        ceiling,
    }
}

/// The inverse of a 2×2 matrix, `None` where it is singular or not
/// finite.
fn inverse2(m: [[f64; 2]; 2]) -> Option<[[f64; 2]; 2]> {
    let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    if !det.is_finite() || det == 0.0 {
        return None;
    }
    Some([
        [m[1][1] / det, -m[0][1] / det],
        [-m[1][0] / det, m[0][0] / det],
    ])
}

/// `[lo, hi]` as an interval, or `None` where it is inverted or not
/// finite.
pub(crate) fn range((lo, hi): (f64, f64)) -> Option<Interval> {
    (lo <= hi && lo.is_finite() && hi.is_finite()).then(|| Interval::from_bounds(lo, hi))
}

/// The middle of an interval.
pub(crate) fn mid(x: Interval) -> f64 {
    geom_core::interval::middle_of(x)
}

/// `φ`'s Hessian over `x`, the hull of its readings over a
/// `splits × splits` grid of `x`'s parts ([`krawczyk_split`]).
fn hessian_over(jets: &Jets<'_>, phi: &ImplicitForm, x: [Interval; 2], splits: u32) -> Read {
    let whole = read(jets, phi, (x[0], x[1]), JetOrder::Second);
    if splits <= 1 {
        return whole;
    }
    let part = |i: u32, k: usize| {
        let (lo, hi) = (certified_lo(x[k]), certified_hi(x[k]));
        let at = |j: u32| lo + (hi - lo) * f64::from(j) / f64::from(splits);
        Interval::from_bounds(at(i), if i + 1 == splits { hi } else { at(i + 1) })
    };
    let mut hessian: Option<[[Interval; 2]; 2]> = None;
    for i in 0..splits {
        for j in 0..splits {
            let h = read(jets, phi, (part(i, 0), part(j, 1)), JetOrder::Second).hessian;
            hessian = Some(match hessian {
                None => h,
                Some(acc) => core::array::from_fn(|a| {
                    core::array::from_fn(|b| Interval::hull(acc[a][b], h[a][b]))
                }),
            });
        }
    }
    Read {
        hessian: hessian.unwrap_or(whole.hessian),
        ..whole
    }
}

/// **`φ` over a box `X` read about its middle `m`**: `φ` and `∇φ` at
/// `m`, `φ` with its first and second partials over `X`
/// ([`hessian_over`]), and `X − m`. Whatever reads `φ` or its slope over
/// a box to second order reads this one centred form: the Krawczyk
/// operator its gradient's zero, a chart its value ([`Self::taylor`]) and
/// its slopes ([`Self::mean_value_along`]).
pub(crate) struct AboutMiddle {
    /// The middle.
    pub(crate) m: [f64; 2],
    /// `φ(m)`.
    pub(crate) value: Interval,
    /// `∇φ(m)`.
    pub(crate) at: [Interval; 2],
    /// `φ`, `∇φ` and `∇²φ` over `X`.
    pub(crate) over: Read,
    /// `X − m`.
    pub(crate) d: [Interval; 2],
}

impl AboutMiddle {
    /// The form over `x`, its Hessian the hull over a `splits × splits`
    /// grid of `x`'s parts.
    pub(crate) fn of(jets: &Jets<'_>, phi: &ImplicitForm, x: [Interval; 2], splits: u32) -> Self {
        #[cfg(test)]
        ABOUT_MIDDLE_READS.with(|c| c.set(c.get() + 1));
        let m = [mid(x[0]), mid(x[1])];
        let point = m.map(Interval::point);
        let about = read(jets, phi, (point[0], point[1]), JetOrder::First);
        Self {
            m,
            value: about.value,
            at: about.gradient,
            over: hessian_over(jets, phi, x, splits),
            d: [x[0] - point[0], x[1] - point[1]],
        }
    }

    /// `φ` over `X` by Taylor's form about the middle,
    /// `φ(m) + ∇φ(m)·(X − m) + ½(X − m)·∇²φ(X)·(X − m)`, sound as
    /// [`Self::mean_value_along`] is.
    pub(crate) fn taylor(&self) -> Interval {
        let ([u, v], h) = (self.d, &self.over.hessian);
        let half = Interval::point(0.5);
        self.value
            + self.at[0] * u
            + self.at[1] * v
            + half * (h[0][0] * u.powi(2) + h[1][1] * v.powi(2))
            + h[0][1] * (u * v)
    }

    /// `∇φ`'s component along the fixed chart direction `e` over `X` by
    /// the mean-value form, `∇φ(m)·e + (e·∇²φ(X))·(X − m)`: the Hessian is
    /// applied to `e` before the box's width is read, so what its rows
    /// share of `X − m` cancels. Sound where `∇φ` is continuous over `X`:
    /// where a knot inside `X` breaks the second derivatives, the Hessian
    /// hulls each span's.
    pub(crate) fn mean_value_along(&self, e: [Interval; 2]) -> Interval {
        let h = &self.over.hessian;
        let turned = |l: usize| e[0] * h[0][l] + e[1] * h[1][l];
        self.at[0] * e[0] + self.at[1] * e[1] + turned(0) * self.d[0] + turned(1) * self.d[1]
    }
}

#[cfg(test)]
std::thread_local! {
    static ABOUT_MIDDLE_READS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Test-only: how many [`AboutMiddle`] forms this thread has read, a
/// reading's cost counted where timing alone would carry it.
#[cfg(test)]
pub(crate) fn about_middle_reads() -> usize {
    ABOUT_MIDDLE_READS.with(core::cell::Cell::get)
}

/// **What the Krawczyk operator reads over a box `x`** (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Krawczyk {
    /// `K ∩ x` is empty: `∇φ` has no zero in `x`.
    Empty,
    /// `K ∩ x`, and whether `K` lies strictly inside `x`.
    Meet([Interval; 2], bool),
}

/// **The Krawczyk box of `x`** ([`Krawczyk`]). `None` where a reading
/// does not certify or the Hessian's midpoint is singular.
pub(crate) fn krawczyk(jets: &Jets<'_>, phi: &ImplicitForm, x: [Interval; 2]) -> Option<Krawczyk> {
    krawczyk_split(jets, phi, x, 1)
}

/// [`krawczyk`] with `∇²φ` over `x` read as the hull of its readings
/// over a `splits × splits` grid of `x`'s parts, which is never wider
/// than one reading over `x` and is narrower where `∇²φ` varies across
/// it.
fn krawczyk_split(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    x: [Interval; 2],
    splits: u32,
) -> Option<Krawczyk> {
    let AboutMiddle { m, at, over, d, .. } = AboutMiddle::of(jets, phi, x, splits);
    let certified = |i: &Interval| i.is_certified();
    if !(at.iter().all(certified) && over.hessian.iter().flatten().all(certified)) {
        return None;
    }
    let y = inverse2(over.hessian.map(|row| row.map(mid)))?;
    let mut k = [Interval::point(0.0); 2];
    for i in 0..2 {
        let mut acc = Interval::point(m[i]);
        for j in 0..2 {
            acc = acc - Interval::point(y[i][j]) * at[j];
            let mut c = Interval::point(if i == j { 1.0 } else { 0.0 });
            for (l, row) in over.hessian.iter().enumerate() {
                c = c - Interval::point(y[i][l]) * row[j];
            }
            acc = acc + c * d[j];
        }
        k[i] = acc;
    }
    if !k.iter().all(certified) {
        return None;
    }
    let (mut inside, mut meet) = (true, [(0.0, 0.0); 2]);
    for (m, (x, k)) in meet.iter_mut().zip(x.iter().zip(&k)) {
        let (x, k) = (x.ends()?, k.ends()?);
        inside &= x.lo() < k.lo() && k.hi() < x.hi();
        *m = (x.lo().max(k.lo()), x.hi().min(k.hi()));
    }
    if meet.iter().any(|m| m.0 > m.1) {
        return Some(Krawczyk::Empty);
    }
    Some(Krawczyk::Meet([range(meet[0])?, range(meet[1])?], inside))
}

/// What a critical point decided Zero is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A definite Hessian: the surfaces touch at one point.
    Touch,
    /// An indefinite Hessian: the section's arcs cross at the point.
    Node,
}

/// **A critical point of `φ` read in a box and decided Zero**
/// ([`decide`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Decided {
    /// The box `K` contracted to, which holds the zero.
    pub(crate) last: [Interval; 2],
    /// A touch or a node, by the sign of the Hessian's determinant over
    /// `last`.
    pub(crate) kind: Kind,
    /// `φ`'s Hessian over `last`.
    pub(crate) hessian: [[Interval; 2]; 2],
    /// `φ`'s value's margin over `last`, decided Zero.
    pub(crate) margin: geom_core::MarginDiag,
}

/// **What [`isolate`] reads of `∇φ`'s zeros in a box.**
#[derive(Clone, Copy, Debug)]
pub(crate) enum Isolated {
    /// The operator proves `∇φ` has no zero in the box (`K ∩ X` empty).
    /// Kept apart from [`Self::Unproved`] so no reader takes an
    /// unreadable box for that proof; the regularity sweep halves both
    /// alike, as C5 counts no cell regular by it.
    NoZero,
    /// No zero proved alone: `K` never fitted inside its box, or a
    /// reading did not certify.
    Unproved,
    /// The box's one zero of `∇φ`, its value's greatest magnitude over
    /// the box it contracted to past the band. That does not decide it
    /// Zero, and does not put the point off the partner either: over a
    /// box that stopped contracting wide, the value may straddle zero.
    NotWithin,
    /// The box's one zero of `∇φ`, read over the box `K` contracted to
    /// while a round still narrowed it, at the operator's round limit:
    /// where that box decides the point Zero, the decision (sound, but
    /// its box wider than the point's); where it does not, `None`, as its
    /// value and determinant are read over more than the point.
    Unsettled(Option<Decided>),
    /// The box's one zero of `∇φ`, its value in band but not decided
    /// zero over the box it contracted to once a round no longer narrows
    /// it: the band's own escalation, at that box's middle.
    InBand((f64, f64), Indeterminate),
    /// The box's one zero of `∇φ`, not decided over the box it contracted
    /// to once a round no longer narrows it: its determinant straddling
    /// zero, or its value or determinant not certified; at that box's
    /// middle.
    Undecided((f64, f64)),
    /// The box's one zero of `∇φ`, decided Zero over the box it
    /// contracted to once a round no longer narrows it.
    Decided(Decided),
}

impl Isolated {
    /// The point decided Zero, if it is one, settled or not.
    pub(crate) fn decided(self) -> Option<Decided> {
        match self {
            Self::Decided(d) | Self::Unsettled(Some(d)) => Some(d),
            _ => None,
        }
    }
}

/// **The one zero of `∇φ` in `x`, read** (C5's critical point, C2's
/// node end): the box `K` is cut to `K ∩ x` and read again, at most
/// [`KRAWCZYK_ROUNDS`] times, each cut keeping every zero of `x`, so a
/// zero proved alone in a cut box (`K` strictly inside it) is `x`'s only
/// one, and a cut that empties proves `x` holds none. Over the box it
/// contracts to, `φ` in metres is decided against the band
/// (`NurbsSectionRead::CriticalValue`), and where it is decided zero the Hessian's
/// determinant decides a touch (positive) or a node (negative).
pub(crate) fn isolate(jets: &Jets<'_>, phi: &ImplicitForm, x: UvRect, band: Band) -> Isolated {
    isolate_split(jets, phi, x, 1, band)
}

/// **The one zero of `∇φ` in `x`, decided Zero** ([`isolate`]); `None`
/// wherever that is not proved.
pub(crate) fn decide(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    x: UvRect,
    band: Band,
) -> Option<Decided> {
    isolate(jets, phi, x, band).decided()
}

/// [`isolate`], each round's `∇²φ` read over a `splits × splits` grid
/// of the box ([`krawczyk_split`]).
fn isolate_split(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    x: UvRect,
    splits: u32,
    band: Band,
) -> Isolated {
    let (Some(bu), Some(bv)) = (range(x.u), range(x.v)) else {
        return Isolated::Unproved;
    };
    let mut b = [bu, bv];
    let (mut proved, mut settled) = (false, false);
    for _ in 0..KRAWCZYK_ROUNDS {
        let (next, inside) = match krawczyk_split(jets, phi, b, splits) {
            None => return Isolated::Unproved,
            Some(Krawczyk::Empty) => return Isolated::NoZero,
            Some(Krawczyk::Meet(next, inside)) => (next, inside),
        };
        let side = |i: Interval| i.ends().map_or(f64::NAN, |i| i.hi() - i.lo());
        let narrower = side(next[0]) < side(b[0]) || side(next[1]) < side(b[1]);
        proved |= inside;
        b = next;
        if !narrower {
            settled = true;
            break;
        }
    }
    if !proved {
        return Isolated::Unproved;
    }
    match read_point(jets, phi, b, band) {
        Isolated::Decided(d) if !settled => Isolated::Unsettled(Some(d)),
        Isolated::Undecided(_) | Isolated::InBand(..) if !settled => Isolated::Unsettled(None),
        read => read,
    }
}

/// **The lone zero of `∇φ` in the box `b` decided** against `band`
/// ([`isolate`]): decided Zero as a touch or a node, not shown within
/// the band, or not decided.
fn read_point(jets: &Jets<'_>, phi: &ImplicitForm, b: [Interval; 2], band: Band) -> Isolated {
    decide_read(&read(jets, phi, (b[0], b[1]), JetOrder::Second), b, band)
}

/// [`read_point`] of `at`, what is read over `b`.
fn decide_read(at: &Read, b: [Interval; 2], band: Band) -> Isolated {
    let at_mid = (mid(b[0]), mid(b[1]));
    let undecided = Isolated::Undecided(at_mid);
    if !at.value.is_certified() {
        return undecided;
    }
    let margin = match decide_magnitude_reported(
        NurbsSectionRead::CriticalValue,
        Margin::of(at.ceiling),
        band,
    ) {
        Ok((Magnitude::Zero, margin)) => margin,
        Ok((Magnitude::Positive, _)) => return Isolated::NotWithin,
        Err(why) => return Isolated::InBand(at_mid, why.erased()),
    };
    let det = at.hessian[0][0] * at.hessian[1][1] - at.hessian[0][1] * at.hessian[1][0];
    let kind = if certified_lo(det) > 0.0 {
        Kind::Touch
    } else if certified_hi(det) < 0.0 {
        Kind::Node
    } else {
        return undecided;
    };
    Isolated::Decided(Decided {
        last: b,
        kind,
        hessian: at.hessian,
        margin,
    })
}

/// How many of the band's escalations, through each axis's chart units
/// per metre, the box about a chain's end reaches that a node is looked
/// for in (D9): room for the Krawczyk operator about a node the end is
/// at, and no measure of that, which is ε in space ([`within`]). On a
/// side of the wall it is as many of ε, or of the end's Newton step where
/// that is longer ([`located`]).
pub(crate) const NODE_END_SEED: f64 = 4.0;

/// How many parts along each axis the node box's `∇²φ` is read over
/// (D9, [`krawczyk_split`]): a node box may reach past the box the
/// march entered. One part passes every node, node-end and carry row
/// at the default ε and 1e-6, and each but the rim-arc carry row at
/// 1e-12, which runs past 900 s there as it does at eight parts, so
/// whether the parts earn their reads is
/// `work/sectarms/the-node-boxs-hessian-splits-no-longer-earn-their-reads`.
// work-bound: unspendable — every part is read, and how wide the second derivatives are turns on how many
pub(crate) const NODE_BOX_SPLITS: u32 = 8;

/// **Whether every point of `node` stands within ε of every point of
/// `end`** in space, in metres (C2's node end): a node read in a box is
/// read at the box's farthest. A distance that does not certify is not
/// within ε. The ℝ³ chain's reading (`super::certify`'s `cube_ends`).
pub(crate) fn stands_within(node: Box3, end: Box3, band: Band) -> bool {
    let squares =
        [node.x - end.x, node.y - end.y, node.z - end.z].map(|c| Certification::powi(c, 2));
    let far = Certification::sqrt(squares[0] + squares[1] + squares[2]);
    far.ends().is_some_and(|far| far.hi() <= band.zero())
}

/// The most a node box's Hessians may differ from the end's, as a share
/// of it ([`alone_in`]).
const NODE_SIDE_TURN: f64 = 0.5;

/// **The node at a chain's end**, and what its box is read by.
pub(crate) struct NodeEnd {
    /// The end on the wall's chart.
    end: (f64, f64),
    /// Each axis's chart units per metre.
    unit: (f64, f64),
    /// The most the end span may reach from the end, in metres:
    /// [`NODE_BOX_REACH`](super::certify::NODE_BOX_REACH) times the
    /// node's settle reach ([`settle_reach`]).
    pub(crate) reach_cap: f64,
    /// `φ`'s Hessian at the end, its middle.
    hessian: [[f64; 2]; 2],
}

/// **The node a chain ends at** (C2's node end), `end` the chain's end on
/// the wall's chart, `unit` each axis's chart units per metre and
/// `domain` the wall's knot rectangle; `None` where the end is not proved
/// to be at one.
///
/// An end is at a node that stands within ε of it, in metres along the
/// wall between the two, whatever the wall's speed does there. Every end
/// answered yes had that distance read, over a box that holds both
/// ([`within`]):
///
/// - Where the box of [`NODE_END_SEED`] escalations about `end` lies
///   strictly inside `domain`, the one zero of `∇φ` in it is decided a
///   node ([`decide`]), and it is measured to over the box it is read in.
/// - Where it does not, the end is on a side or a corner of the wall, or
///   nearer one than the box, and the zero may lie past it. The end is
///   read one order down, at the end itself ([`end_at_side`]), and the
///   node is found and measured to on the wall carried past the side
///   ([`located`]). A node that may stand past the side is no point of the
///   wall, and the end stands for it only where the wall itself is within
///   ε, over the widest box the node has, of one whose node is the end
///   ([`opens_within`]).
///
/// A chain whose end stands farther than that from the node, or at no
/// node, has no node end.
pub(crate) fn node_end(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    (end, unit, domain): ((f64, f64), (f64, f64), UvRect),
    band: Band,
) -> Option<NodeEnd> {
    #[cfg(test)]
    if crate::pcurve_cache::mutants::node_end_unread() {
        return None;
    }
    let seed = NODE_END_SEED * band.escalate();
    let seeded = about(end, (seed * unit.0, seed * unit.1));
    let inside = strictly_inside(seeded, domain);
    let (at, side) = if inside {
        let at = decide(jets, phi, seeded, band).filter(|d| d.kind == Kind::Node)?;
        if !within(jets, end, at.last, band) {
            return None;
        }
        (at, None)
    } else {
        // The first-order distance, read at the end alone, says no before
        // the wall is carried.
        let read = end_at_side(jets, phi, (end, domain), band)
            .filter(|read| certified_hi(read.step) <= band.zero())?;
        let node = located(&Carried(jets), phi, (end, &read, unit), band)?;
        if !within(&Carried(jets), end, node, band) {
            return None;
        }
        let on_the_wall = (0..2).all(|i| {
            let (lo, hi) = [domain.u, domain.v][i];
            lo <= certified_lo(node[i]) && certified_hi(node[i]) <= hi
        });
        (read.at, (!on_the_wall).then_some(read.gradient))
    };
    let reach_cap = super::certify::NODE_BOX_REACH * settle_reach(jets, phi, &at, unit, band)?;
    if let Some(gradient) = side {
        let metres = super::certify::NODE_BOX_REACH * reach_cap;
        let widest = about(end, (metres * unit.0, metres * unit.1));
        let x = super::one_arc::meet(widest, domain)?;
        if !opens_within(jets, phi, (end, gradient, x), band) {
            return None;
        }
    }
    Some(NodeEnd {
        end,
        unit,
        reach_cap,
        hessian: at.hessian.map(|row| row.map(mid)),
    })
}

/// The rectangle of half-widths `half` about `c`.
fn about(c: (f64, f64), half: (f64, f64)) -> UvRect {
    UvRect {
        u: (c.0 - half.0, c.0 + half.0),
        v: (c.1 - half.1, c.1 + half.1),
    }
}

fn strictly_inside(r: UvRect, domain: UvRect) -> bool {
    domain.u.0 < r.u.0 && r.u.1 < domain.u.1 && domain.v.0 < r.v.0 && r.v.1 < domain.v.1
}

/// What a chain's end on a side of the wall reads of a node
/// ([`end_at_side`]).
pub(crate) struct SideEnd {
    /// `φ` at the end, decided Zero, and its indefinite Hessian there.
    at: Decided,
    /// `∇φ` at the end.
    gradient: [Interval; 2],
    /// How far in space the Newton step to `∇φ`'s zero moves the wall's
    /// point, in metres.
    pub(crate) step: Interval,
}

/// **A node read at a chain's end alone**, for an end on a side or a
/// corner of the wall or within a node seed of one: everything is read
/// at the point `end`, so nothing past the wall is.
///
/// `φ` there is decided Zero and its Hessian `H` indefinite
/// ([`read_point`]), and `∇φ`, the sine of the surfaces' angle there, is
/// read as a distance: the Newton step `δ = H⁻¹·∇φ`, how far off
/// `∇φ`'s zero stands to first order, and how far it moves the wall's
/// point, `‖S_u·δu + S_v·δv‖` in space. No
/// reading here is over a box, so a rigid map of the pair moves the
/// step by its rounding alone.
///
/// Where the step is shown past the band at every member
/// ([`NurbsSectionRead::NodeApart`]) `φ` is not asked: the end has no node
/// whatever it reads, and over a box its ceiling may stand past the band
/// beside a member's Zero. A step open between the two leaves its
/// escalation beside what `φ` reads, since some members ask and some do
/// not.
/// Its one caller ([`node_end`]) takes a step within ε alone, so an end
/// answered `None` here is one that it would leave.
///
/// This places no node: how far the wall runs to `∇φ`'s zero is not read
/// at the end, where the wall may be slow and fast beside it
/// ([`located`]).
pub(crate) fn end_at_side(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    (end, domain): ((f64, f64), UvRect),
    band: Band,
) -> Option<SideEnd> {
    let within = |x: f64, (lo, hi): (f64, f64)| lo <= x && x <= hi;
    if !(within(end.0, domain.u) && within(end.1, domain.v)) {
        return None;
    }
    let b = [Interval::point(end.0), Interval::point(end.1)];
    let at = read(jets, phi, (b[0], b[1]), JetOrder::Second);
    let apart = step_floor(jets, &at, b)
        .map(|floor| decide_apart(NurbsSectionRead::NodeApart, DistanceFloor::of(floor), band));
    let shown = matches!(apart, Some(Ok(Apart::Shown(_))));
    #[cfg(test)]
    let shown = shown && !crate::pcurve_cache::mutants::node_end_value_first();
    if shown {
        return None;
    }
    let at = decide_read(&at, b, band)
        .decided()
        .filter(|d| d.kind == Kind::Node)?;
    let gradient = read(jets, phi, (b[0], b[1]), JetOrder::First).gradient;
    let y = inverse2(at.hessian.map(|row| row.map(mid)))?;
    let step = moved(jets, b, newton(y, gradient))?;
    Some(SideEnd { at, gradient, step })
}

/// **The least that each member's Newton step at `b` moves the wall's
/// point**, in metres, `at` what is read there. The step `δ` has
/// `H·δ = ∇φ`, so `‖δ‖ ≥ ‖∇φ‖/‖H‖`, and the wall's Jacobian `J` moves its
/// point by at least `σ‖δ‖`, its least singular value `σ` at least
/// `|S_u × S_v|/‖J‖` (Frobenius norms). No inverse is read, so a wall whose
/// Hessian vanishes has one too: past every length beside a gradient, and
/// zero without.
fn step_floor(jets: &Jets<'_>, at: &Read, b: [Interval; 2]) -> Option<Interval> {
    let norm = |x: &[Interval]| {
        let squares = x.iter().map(|&x| Certification::powi(x, 2));
        Certification::sqrt(squares.fold(Interval::point(0.0), |sum, x| sum + x))
    };
    let wall = jet(jets, b[0], b[1], JetOrder::First);
    let (du, dv, area) = (wall.du, wall.dv, wall.du.cross(wall.dv));
    let tilt = norm(&at.gradient) * norm(&[area.x, area.y, area.z]);
    let turn = norm(&at.hessian.concat()) * norm(&[du.x, du.y, du.z, dv.x, dv.y, dv.z]);
    let (tilt, turn) = (tilt.ends()?, turn.ends()?);
    // An end over a divisor that vanishes: no length bounds it.
    let over = |tilt: f64, turn: f64| {
        if tilt <= 0.0 {
            Interval::point(0.0)
        } else if turn <= 0.0 {
            Interval::from_bounds(f64::MAX, f64::INFINITY)
        } else {
            Interval::point(tilt) / Interval::point(turn)
        }
    };
    let (least, most) = (over(tilt.lo(), turn.hi()), over(tilt.hi(), turn.lo()));
    Some(Interval::from_bounds(
        certified_lo(least),
        certified_hi(most),
    ))
}

/// `Y·g`, `y` a point matrix.
fn newton(y: [[f64; 2]; 2], g: [Interval; 2]) -> [Interval; 2] {
    y.map(|row| Interval::point(row[0]) * g[0] + Interval::point(row[1]) * g[1])
}

/// `‖S_u·δu + S_v·δv‖` in metres, `S_u` and `S_v` over the box `x`: where
/// `x` holds a point and that point moved by `δ`, how far apart in space
/// the wall holds the two. `None` where it does not read.
fn moved(jets: &Jets<'_>, x: [Interval; 2], [du, dv]: [Interval; 2]) -> Option<Interval> {
    let wall = jet(jets, x[0], x[1], JetOrder::First);
    let squares = [
        wall.du.x * du + wall.dv.x * dv,
        wall.du.y * du + wall.dv.y * dv,
        wall.du.z * du + wall.dv.z * dv,
    ]
    .map(|c| Certification::powi(c, 2));
    let moved = Certification::sqrt(squares[0] + squares[1] + squares[2]);
    moved.is_certified().then_some(moved)
}

/// **Whether every point of the box `x` stands within ε of `end`** along
/// the wall, in metres: the image of the straight chart segment from
/// `end` to the point is at most `‖S_u·δu + S_v·δv‖` long, the wall's
/// speeds read over the whole of the box both lie in ([`moved`]).
fn within(jets: &Jets<'_>, end: (f64, f64), x: [Interval; 2], band: Band) -> bool {
    let e = [Interval::point(end.0), Interval::point(end.1)];
    let held = core::array::from_fn(|i| Interval::hull(x[i], e[i]));
    moved(jets, held, [held[0] - e[0], held[1] - e[1]])
        .is_some_and(|far| certified_hi(far) <= band.zero())
}

/// **Whether the wall's tilt off its partner at `end` opens at most ε
/// over the box `x`**, in metres, `gradient` `∇φ` there: `φ` less its
/// linear part about the end differs from `φ` by at most
/// `|φ_u|·|u − u₀| + |φ_v|·|v − v₀|` over `x`. A wall that near this one
/// all over the box has its node at the end itself.
fn opens_within(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    (end, gradient, x): ((f64, f64), [Interval; 2], UvRect),
    band: Band,
) -> bool {
    let (Some(u), Some(v)) = (range(x.u), range(x.v)) else {
        return false;
    };
    let mut opens = Interval::point(0.0);
    for (g, side, at) in [(gradient[0], u, end.0), (gradient[1], v, end.1)] {
        let Some(part) = (g * (side - Interval::point(at))).ends() else {
            return false;
        };
        opens = opens + Interval::from_bounds(0.0, part.mag());
    }
    let Some(opens) = opens.ends() else {
        return false;
    };
    let (at, phi) = seated_jet(jets, phi, (u, v), JetOrder::Point);
    let p = at.point;
    let over = phi.framed(super::enclose::Box3 {
        x: p.x,
        y: p.y,
        z: p.z,
    });
    phi.ceiling_metres(opens.hi(), over) <= band.zero()
}

/// **Where the node of a chain's end on a side stands**, on the wall
/// `jets` carries past its sides ([`Carried`]): a box that holds one zero
/// of `∇φ` and only it, `read` what the end itself reads.
///
/// With `e` the end, `δ` its Newton step and `d` the larger of `δ` and ε,
/// per axis in the chart speeds' metres, the zeros of `∇φ` in the box `B`
/// of half-width [`NODE_END_SEED`]`·d` about `e` lie in
/// `K = e − δ + (I − Y·∇²φ(B))·(B − e)`, the Krawczyk operator about `e`.
/// Where `K` lies strictly inside `B`, `B` holds one, and `B` is cut to
/// `K` and read again while that narrows it, at most [`KRAWCZYK_ROUNDS`]
/// times. `None` where it is not, or where a crease crosses `B`.
///
/// It is the only node the end's box can hold on the wall: over that box
/// `‖I − Y·∇²φ‖ ≤ ½` ([`alone_in`]), which puts a zero in it within
/// `2·|δ|` of the end, inside `B`.
fn located(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    (end, read, unit): ((f64, f64), &SideEnd, (f64, f64)),
    band: Band,
) -> Option<[Interval; 2]> {
    let y = inverse2(read.at.hessian.map(|row| row.map(mid)))?;
    let step = newton(y, read.gradient);
    let (du, dv) = step[0].ends().zip(step[1].ends())?;
    let d = NODE_END_SEED * (du.mag() / unit.0).max(dv.mag() / unit.1).max(band.zero());
    let b = about(end, (d * unit.0, d * unit.1));
    if !jets.smooth_in(UvWindow::new(b.u.0, b.u.1, b.v.0, b.v.1)?) {
        return None;
    }
    let e = [Interval::point(end.0), Interval::point(end.1)];
    let mut held = [range(b.u)?, range(b.v)?];
    for round in 0..KRAWCZYK_ROUNDS {
        let turn = turn(y, hessian_over(jets, phi, held, 1).hessian);
        let k: [Interval; 2] = core::array::from_fn(|i| {
            e[i] - step[i] + turn[i][0] * (held[0] - e[0]) + turn[i][1] * (held[1] - e[1])
        });
        let mut inside = true;
        for (held, k) in held.iter().zip(&k) {
            let (held, k) = held.ends().zip(k.ends())?;
            inside &= held.lo() < k.lo() && k.hi() < held.hi();
        }
        if !inside {
            // Proved in the first round, or not at all.
            return (round > 0).then_some(held);
        }
        // The operator is about `e`, so what is read next holds it.
        held = core::array::from_fn(|i| Interval::hull(k[i], e[i]));
    }
    Some(held)
}

/// `I − Y·h`: how far the Hessians `h` turn from the one `y` inverts.
fn turn(y: [[f64; 2]; 2], h: [[Interval; 2]; 2]) -> [[Interval; 2]; 2] {
    core::array::from_fn(|i| {
        core::array::from_fn(|j| {
            Interval::point(if i == j { 1.0 } else { 0.0 })
                - Interval::point(y[i][0]) * h[0][j]
                - Interval::point(y[i][1]) * h[1][j]
        })
    })
}

/// **Whether the box `x` of the wall holds no critical point of `φ` but
/// the node at its end**, for a box a side of the wall cuts: `x` lies in
/// the knot rectangle, no crease crosses it, and over it `φ`'s Hessian is
/// within [`NODE_SIDE_TURN`] of the end's `H`, `‖I − H⁻¹·∇²φ(x)‖ ≤ ½`
/// with each axis in the chart speeds' metres.
///
/// Every matrix of `∇²φ(x)` is then invertible, so `∇φ` is one-to-one on
/// `x` and has at most one zero there; and none is definite, `H` being
/// indefinite. Where the node was found from the end ([`located`]), that
/// zero, if the wall holds it, is the node found.
fn alone_in(jets: &Jets<'_>, phi: &ImplicitForm, node: &NodeEnd, x: UvRect) -> bool {
    let window = UvWindow::new(x.u.0, x.u.1, x.v.0, x.v.1);
    if !window.is_some_and(|w| jets.smooth_in(w)) {
        return false;
    }
    let (Some(bu), Some(bv), Some(y)) = (range(x.u), range(x.v), inverse2(node.hessian)) else {
        return false;
    };
    let over = hessian_over(jets, phi, [bu, bv], NODE_BOX_SPLITS).hessian;
    let turned = turn(y, over);
    let unit = [node.unit.0, node.unit.1];
    (0..2).all(|i| {
        let mut row = Interval::point(0.0);
        for j in 0..2 {
            // Entry `(i, j)` carries axis `j`'s chart units to axis `i`'s.
            let c = turned[i][j] * Interval::point(unit[j]) / Interval::point(unit[i]);
            let Some(c) = c.ends() else {
                return false;
            };
            row = row + Interval::from_bounds(0.0, c.mag());
        }
        certified_hi(row) <= NODE_SIDE_TURN
    })
}

/// **The node box at a chain's end** (C2's node end), as its half-widths
/// along `u` and `v` about the chain's end on the wall's chart, `node`
/// the end's node and `reach` metres the box's measure: how far the
/// chain's end span reaches from the end, or less where the span is long.
///
/// - **The box is the node's:** [`NODE_BOX_REACH`] times `reach`, where
///   `reach` is at most [`NODE_BOX_REACH`] times the node's settle reach
///   `√(NODE_SETTLE_FLOOR·ε′/σ)` metres, `ε′` the band's escalation and
///   `σ` the least singular value of the node's Hessian in metres per
///   metre² (its form's Hessian over a bound on its gradient's length),
///   so `√(ε′/σ)` is C2's `√(εR)`. A march's settled samples stop where
///   `|∇φ|·d` reaches [`NODE_SETTLE_FLOOR`] of its tolerance
///   (`super::ends::Ends::enter`), within the settle reach of the node,
///   or at the box the march entered, whichever is farther. The box is
///   never wider than [`NODE_BOX_REACH`]² settle reaches, however far
///   the end span reaches.
///   That is no small distance: it grows as `1/√σ`, so where the
///   surfaces part slowly the box may hold most of an edge (0.7 m of one
///   that parts at 0.02 rad a metre, at ε 1e-6). What bounds it there is
///   the claim, that it holds the node alone.
/// - **It holds the node alone:** where the box lies strictly inside
///   `domain`, read again over the whole box, its one zero of `∇φ` is
///   the node; where a side of the wall cuts it, the part of it on the
///   wall holds no other critical point ([`alone_in`]), and the part
///   past the side is no part of the wall and is not read.
///
/// `None` wherever any of that is not proved.
///
/// [`NODE_BOX_REACH`]: super::certify::NODE_BOX_REACH
/// [`NODE_SETTLE_FLOOR`]: super::ends::NODE_SETTLE_FLOOR
pub(crate) fn node_box(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    (node, domain, reach): (&NodeEnd, UvRect, f64),
    band: Band,
) -> Option<(f64, f64)> {
    if !(reach > 0.0 && reach <= node.reach_cap) {
        return None;
    }
    let metres = super::certify::NODE_BOX_REACH * reach;
    let half = (metres * node.unit.0, metres * node.unit.1);
    let held = about(node.end, half);
    let alone = if strictly_inside(held, domain) {
        isolate_split(jets, phi, held, NODE_BOX_SPLITS, band)
            .decided()
            .is_some_and(|d| d.kind == Kind::Node)
    } else {
        super::one_arc::meet(held, domain).is_some_and(|x| alone_in(jets, phi, node, x))
    };
    alone.then_some(half)
}

/// **How far from a node a march's settled samples stop**, in metres
/// (`super::ends::Ends::enter`): `√(NODE_SETTLE_FLOOR·ε′/σ)`, `ε′` the
/// band's escalation and `σ` the least singular value of the node's
/// Hessian `at.hessian` in metres per metre², each chart axis through
/// `unit` (its chart units per metre) and the form through a bound on
/// its gradient's length there. `None` where it does not read finite.
fn settle_reach(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    at: &Decided,
    unit: (f64, f64),
    band: Band,
) -> Option<f64> {
    let p = jet(jets, at.last[0], at.last[1], JetOrder::Point).point;
    let g = phi.gradient_sup(phi.framed(super::enclose::Box3 {
        x: p.x,
        y: p.y,
        z: p.z,
    }));
    let h = at.hessian.map(|row| row.map(mid));
    let (a, b, c) = (
        h[0][0] * unit.0 * unit.0 / g,
        h[0][1] * unit.0 * unit.1 / g,
        h[1][1] * unit.1 * unit.1 / g,
    );
    // A symmetric 2×2's eigenvalues; the least magnitude is its least
    // singular value.
    let (mean, spread) = (0.5 * (a + c), libm::hypot(0.5 * (a - c), b));
    let sigma = (mean - spread).abs().min((mean + spread).abs());
    let reach = (super::ends::NODE_SETTLE_FLOOR * band.escalate() / sigma).sqrt();
    (reach.is_finite() && reach > 0.0).then_some(reach)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod member_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod side_rows {
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{alone_in, node_end};
    use crate::ssi::enclose::NurbsBoxes;
    use crate::ssi::exhaust::UvRect;
    use crate::ssi::residual::ImplicitForm;

    /// Whether the node at the corner `(0, 0)` of `wall`, against `z = 0`,
    /// is proved alone over `[0, u] × [0, v]`.
    fn alone(wall: &NurbsSurface<f64>, u: f64, v: f64) -> bool {
        let level = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let form = ImplicitForm::of(&level).expect("a plane");
        let band = Band::linear(Tol::witness()).expect("a band");
        let jets = NurbsBoxes::new(wall);
        let unit = UvRect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        };
        let node = node_end(&jets, &form, ((0.0, 0.0), (1.0, 1.0), unit), band)
            .expect("a node at the corner");
        alone_in(
            &jets,
            &form,
            &node,
            UvRect {
                u: (0.0, u),
                v: (0.0, v),
            },
        )
    }

    /// The wall `(x, y, y·h(x))` over the unit square, `h` given by its
    /// Bézier coefficients over `x`'s knots.
    fn wall(knots: Vec<f64>, degree: usize, h: &[(f64, f64)]) -> NurbsSurface<f64> {
        let line = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = h
            .iter()
            .flat_map(|&(x, z)| [Point3::new(x, 0.0, 0.0), Point3::new(x, 1.0, z)])
            .collect();
        let weights = vec![1.0; control.len()];
        NurbsSurface::new(
            KnotVector::clamped(knots, degree).unwrap(),
            line,
            control,
            weights,
        )
        .unwrap()
    }

    /// **A corner's node is alone only where no other critical point is
    /// on the wall in the box.** `φ = y·x(1 − 2x)` has a node at the
    /// corner `(0, 0)` and another on the same side at `(½, 0)`; its
    /// Hessian turns from the corner's by `4x + 4y` of it. A box short of
    /// the half turn is the corner's; one that holds the second node, or
    /// turns past the half without reaching it, is not. Red where the box
    /// is claimed on the end's reading alone.
    #[test]
    fn a_box_on_a_side_holding_a_second_node_is_not_claimed() {
        let wall = wall(
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
            &[(0.0, 0.0), (0.5, 0.5), (1.0, -1.0)],
        );
        assert!(alone(&wall, 0.05, 0.05));
        assert!(!alone(&wall, 0.1, 0.05), "past the half turn");
        assert!(!alone(&wall, 0.6, 0.01), "the second node inside");
    }

    /// **A crease inside the box ends the claim.** `φ = y·h(x)`, `h`
    /// rising at 1 to `x = 0.02` and at 1.1 past it: the Hessian turns by
    /// a tenth alone, and `∇φ` jumps on the crease, so a box over it says
    /// nothing of a zero there. Red without the smoothness test.
    #[test]
    fn a_box_over_a_crease_beside_the_node_is_not_claimed() {
        let wall = wall(
            vec![0.0, 0.0, 0.02, 1.0, 1.0],
            1,
            &[(0.0, 0.0), (0.02, 0.02), (1.0, 0.02 + 1.1 * 0.98)],
        );
        assert!(alone(&wall, 0.01, 0.05));
        assert!(!alone(&wall, 0.05, 0.05));
    }

    /// The wall `(p·u + u², W·v, W·v·m·(u − node))` over the unit square,
    /// `W = 0.3` and `m = 0.2`: its row `v = 0` lies on `z = 0`, and is
    /// tangent to it at `u = node`, `p·node + node²` metres from the
    /// corner `(0, 0)`. It runs `p` metres a unit of `u` at the corner and
    /// `p + 2·node` at the node.
    fn speeding_up(p: f64, node: f64) -> NurbsSurface<f64> {
        let (w, m) = (0.3, 0.2);
        let control = [(0.0, 0.0), (0.5 * p, 0.5), (p + 1.0, 1.0)]
            .into_iter()
            .flat_map(|(x, u)| {
                [
                    Point3::new(x, 0.0, 0.0),
                    Point3::new(x, w, w * m * (u - node)),
                ]
            })
            .collect();
        NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            vec![1.0; 6],
        )
        .unwrap()
    }

    /// `(p, node)` of the walls ([`speeding_up`]) whose Newton step at the
    /// corner moves the wall's point half of `eps` or, on the wall at rest
    /// there, not at all, and whose node stands `far` times `eps` along
    /// the row, for each `far`.
    fn past(eps: f64) -> Vec<(f64, (f64, f64))> {
        let slow = [2500.0, 25.5, 3.28].map(|far: f64| {
            let node = ((far - 0.5) * eps).sqrt();
            (far, (0.5 * eps / node, node))
        });
        let rest = (400.0, (0.0, (400.0 * eps).sqrt()));
        slow.into_iter().chain([rest]).collect()
    }

    /// `z = 0`, and the unit cylinder about a parallel to `x` it is
    /// tangent to along the wall's row.
    fn partners() -> [Surface<f64>; 2] {
        [
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            },
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, -1.0),
                    Vec3::unit_x(),
                    Vec3::unit_z(),
                ),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            },
        ]
    }

    /// **An end's distance from its node is read over the wall between
    /// them.** Each corner of [`past`] reads a node, the Newton step there
    /// within ε, and the node stands farther than ε along the row, the
    /// wall having sped up on the way: the corner is at no node.
    #[test]
    fn a_node_past_where_the_wall_speeds_up_is_not_its_ends() {
        let band = Band::linear(Tol::witness()).expect("a band");
        for partner in partners() {
            let form = ImplicitForm::of(&partner).expect("the partner's form");
            for (far, (p, node)) in past(band.zero()) {
                let wall = speeding_up(p, node);
                let charted = crate::ssi::ChartedNurbs::mint(&wall).expect("the wall mints");
                let (jets, at) = (charted.boxes(), (0.0, 0.0));
                let domain = jets.domain();
                let step = super::end_at_side(jets, &form, (at, domain), band)
                    .expect("the corner reads a node")
                    .step;
                assert!(step.hi() <= band.zero(), "{far} ε off: the step {step:?}");
                let node = node_end(jets, &form, (at, charted.speeds().pad(1.0), domain), band);
                assert!(node.is_none(), "{far} ε off, and the corner is at it");
            }
        }
    }

    /// The row `v = 0` of a wall whose row is `(p·u + u², 0, 0)`.
    fn row(p: f64) -> geom::NurbsCurve3<f64> {
        geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            [0.0, 0.5 * p, p + 1.0]
                .map(|x| Point3::new(x, 0.0, 0.0))
                .to_vec(),
            vec![1.0; 3],
        )
        .unwrap()
    }

    /// The certificate a trace mints ([`crate::ssi::certify::certify_located`])
    /// of the whole row `v = 0` ([`row`]) of `wall` against `partner`, a
    /// chain of one span.
    fn traced(
        partner: &Surface<f64>,
        wall: &NurbsSurface<f64>,
        p: f64,
    ) -> Result<crate::ssi::certify::SsiCertificate, crate::ssi::certify::Located> {
        use crate::ssi::certify::{Lane, Limbs, certify_located};
        use geom_core::Point2;
        let charted = crate::ssi::ChartedNurbs::mint(wall).expect("the wall mints");
        let carrier = row(p);
        let pcurve = geom::NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)],
            vec![1.0; 2],
        )
        .unwrap();
        certify_located(
            &carrier,
            Lane::Chart {
                partner,
                wall: charted,
                pcurve: &pcurve,
            },
            1.0,
            Band::linear(Tol::witness()).expect("a band"),
            Limbs::All,
        )
    }

    /// **A trace refuses an edge tangent to its partner past its end**,
    /// however little the Newton step at the end reads ([`past`]): the
    /// angle falls to zero inside the edge. On a wall as fast at its
    /// corner as past it, the node ε/2 off certifies and 30 ε off
    /// refuses.
    #[test]
    fn a_trace_refuses_a_node_past_where_the_wall_speeds_up() {
        let eps = Band::linear(Tol::witness()).expect("a band").zero();
        for partner in partners() {
            for (far, at) in past(eps) {
                let got = traced(&partner, &speeding_up(at.0, at.1), at.0);
                assert!(got.is_err(), "the node {far} ε along the edge: {got:?}");
            }
            let near = traced(&partner, &speeding_up(1.0, 0.5 * eps), 1.0);
            assert!(near.is_ok(), "the node ε/2 along the edge: {near:?}");
            let off = traced(&partner, &speeding_up(1.0, 30.0 * eps), 1.0);
            assert!(off.is_err(), "the node 30 ε along the edge: {off:?}");
        }
    }

    /// The wall `(p·u + u², W·v, W·m·(v·(u − node) + a·v²))`, `W = 0.3`,
    /// over `u ∈ [0, 1]` and `v ∈ [from, 1]`, `from` 0 or −1. It meets
    /// `z = 0` along its row `v = 0` and along `u = node − a·v`, which
    /// cross at `u = node`: for `node < 0`, past the side `u = 0`, where
    /// the second line enters the wall at `v = node/a`.
    fn skew(p: f64, node: f64, (m, a, from): (f64, f64, f64)) -> NurbsSurface<f64> {
        let w = 0.3;
        // `v` and `v²` over `[from, 1]` in Bernstein form.
        let (first, second) = if from == 0.0 {
            ([0.0, 0.5, 1.0], [0.0, 0.0, 1.0])
        } else {
            ([-1.0, 0.0, 1.0], [1.0, -1.0, 1.0])
        };
        let control = [(0.0, 0.0), (0.5 * p, 0.5), (p + 1.0, 1.0)]
            .into_iter()
            .flat_map(|(x, u)| {
                core::array::from_fn::<_, 3, _>(|j| {
                    let z = w * m * ((u - node) * first[j] + a * second[j]);
                    Point3::new(x, w * first[j], z)
                })
            })
            .collect();
        NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            KnotVector::clamped(vec![from, from, from, 1.0, 1.0, 1.0], 2).unwrap(),
            control,
            vec![1.0; 9],
        )
        .unwrap()
    }

    /// The shapes [`skew`] is read at, `(a, from)`: the second line along
    /// the side's own direction, across it on a corner, and on a side.
    const SKEWS: [(f64, f64); 5] = [
        (0.0, 0.0),
        (-1.0, 0.0),
        (-0.2, 0.0),
        (1.0, -1.0),
        (-1.0, -1.0),
    ];

    /// Whether the certificate has a node at the row's start.
    fn starts_at_a_node(tube: &crate::ssi::SsiTube) -> bool {
        matches!(tube, crate::ssi::SsiTube::Chart { nodes, .. } if nodes[0].is_some())
    }

    /// **An end is no node's that stands past the wall's side farther than
    /// ε from it**, on a wall slow or at rest at the side as on a fast one:
    /// a trace of the row certifies the end as an arc's, or refuses where
    /// the angle there is in the band. On the fast wall the node ε/2 past
    /// certifies as the end's.
    #[test]
    fn a_trace_reads_no_node_farther_past_the_side_than_eps() {
        let eps = Band::linear(Tol::witness()).expect("a band").zero();
        let r = eps.sqrt();
        let [plane, _] = partners();
        for (a, from) in SKEWS {
            let at = |p, node| traced(&plane, &skew(p, node, (0.2, a, from)), p);
            let near = at(1.0, -0.5 * eps).expect("the node ε/2 past the side");
            assert!(starts_at_a_node(&near.tube), "a {a} from {from}: {near:?}");
            let arc = |c: crate::ssi::certify::SsiCertificate, p: f64, node: f64| {
                let said = format!("a {a} from {from} p {p} node {node}: {c:?}");
                assert!(!starts_at_a_node(&c.tube), "{said}");
            };
            // Its crossing angle is in the band at every ε.
            let in_band = -30.0 * eps;
            if let Ok(c) = at(1.0, in_band) {
                arc(c, 1.0, in_band);
            }
            for (p, node) in [
                (r, -0.5 * r),
                (0.01 * r, -50.0 * r),
                (1e-5, -0.5 * eps / 1e-5),
                (0.0, -0.05),
                (0.0, -0.5),
                (0.0, -20.0 * r),
            ] {
                let c = at(p, node);
                arc(
                    c.unwrap_or_else(|e| panic!("a {a} from {from} p {p} node {node}: {e:?}")),
                    p,
                    node,
                );
            }
        }
    }

    /// **The edge certificate at rest reads the same**: on a wall slow at
    /// its side, `∛ε` metres a unit, whose node is ε/2 past it, the second
    /// line enters the wall `0.15·∛ε⁻¹` ε from the end, and the edge along
    /// the row refuses.
    #[test]
    fn an_edge_at_rest_reads_no_node_off_a_second_arc_beside_its_end() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let eps = band.zero();
        let [plane, _] = partners();
        let at = |p: f64, node: f64| {
            crate::edge_nurbs::plane_nurbs_limbs(
                &geom::Curve3::Nurbs(std::sync::Arc::new(row(p))),
                (0.0, 1.0),
                &plane,
                &skew(p, node, (0.2, -1.0, 0.0)),
                geom_core::test_support::fixture_lever(2.0 * (p + 1.0)),
                band,
            )
        };
        let near = at(1.0, -0.5 * eps).expect("the node ε/2 past a fast wall's side");
        assert!(starts_at_a_node(&near.tube), "{near:?}");
        let slow = eps.cbrt();
        let off = at(slow, -0.5 * eps / slow);
        assert!(off.is_err(), "{off:?}");
    }

    /// **Past the side the node is measured to on the wall carried on**,
    /// and not by how near the wall is to one whose node is the end: the
    /// row at rest at the side, its node `far` ε past it along the row,
    /// and the wall so nearly level that the two walls stand within ε all
    /// over the node's box.
    #[test]
    fn a_level_walls_node_past_its_side_is_measured_to() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let [plane, _] = partners();
        let form = ImplicitForm::of(&plane).expect("a plane's form");
        let at = |far: f64| {
            let wall = skew(0.0, -(far * band.zero()).sqrt(), (1e-5, 0.0, 0.0));
            let charted = crate::ssi::ChartedNurbs::mint(&wall).expect("the wall mints");
            let jets = charted.boxes();
            let end = ((0.0, 0.0), charted.speeds().pad(1.0), jets.domain());
            node_end(jets, &form, end, band).is_some()
        };
        assert!(at(0.01), "a hundredth of ε past the side");
        for far in [1.5, 4.0, 9.0] {
            assert!(!at(far), "{far} ε past the side");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod translation_rows {
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Tol, Vec3};

    use super::read;
    use crate::ssi::enclose::JetOrder;
    use crate::ssi::enclose::NurbsBoxes;
    use crate::ssi::residual::ImplicitForm;

    /// The nearly osculating pair moved `t` along `x`: the biquadratic
    /// wall `z = 0.505x² + 0.495y²` over `[t − 0.1, t + 0.1] × [−0.1, 0.1]`
    /// (its chart `x = t − 0.1 + 0.2u`, `y = −0.1 + 0.2v`) and the unit
    /// sphere resting on it at `(t, 0, 1)`, touching it at the chart's
    /// middle.
    fn osculating(t: f64) -> (NurbsSurface<f64>, Surface<f64>) {
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        // The quadratic `a·s²` over `s ∈ [−0.1, 0.1]` in Bernstein form.
        let bern = |a: f64| [a * 0.01, -a * 0.01, a * 0.01];
        let (zx, zy) = (bern(0.505), bern(0.495));
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                #[allow(clippy::cast_precision_loss)]
                let (x, y) = (t - 0.1 + 0.1 * i as f64, -0.1 + 0.1 * j as f64);
                Point3::new(x, y, zx[i] + zy[j])
            })
            .collect();
        let wall = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap();
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(t, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        (wall, sphere)
    }

    /// **`φ`'s Hessian over a box reads as wide wherever the pair
    /// stands.** The nearly osculating pair at the origin and moved 10 m,
    /// 1 km and 100 km along `x`, its Hessian read over the box a
    /// sixty-fourth of the chart wide about the touch: each entry's width
    /// is the origin's, up to the rounding of the moved net's
    /// coordinates, `2⁻⁴⁰·(1 + t)`, and at the origin each is below
    /// `10⁻⁶` (`φ_uu` `7.93e-7`). Red against the interval
    /// `ders` at the box's parameters, the reading this replaced: 0.054
    /// at the origin, 70 at 10 m and `6.7e9` at 100 km.
    #[test]
    fn the_hessian_over_a_box_does_not_grow_with_the_pairs_distance() {
        let (lo, hi) = (0.5 - 1.0 / 128.0, 0.5 + 1.0 / 128.0);
        let span = Interval::from_bounds(lo, hi);
        let widths = |t: f64| {
            let (wall, sphere) = osculating(t);
            let form = ImplicitForm::of(&sphere).expect("a sphere");
            let jets = NurbsBoxes::new(&wall);
            let h = read(&jets, &form, (span, span), JetOrder::Second).hessian;
            assert!(
                h.iter().flatten().all(|e| e.is_certified()),
                "the Hessian at {t} m does not certify: {h:?}"
            );
            h.map(|row| row.map(|e| e.hi() - e.lo()))
        };
        let origin = widths(0.0);
        assert!(
            origin.iter().flatten().all(|w| *w < 1e-6),
            "the Hessian at the origin reads {origin:?} wide"
        );
        for t in [10.0, 1.0e3, 1.0e5] {
            let moved = widths(t);
            for (a, b) in origin.iter().flatten().zip(moved.iter().flatten()) {
                assert!(
                    (b - a).abs() <= (1.0 + t) * 2f64.powi(-40),
                    "a Hessian entry reads {b:e} wide at {t} m, {a:e} at the origin"
                );
            }
        }
    }
}
