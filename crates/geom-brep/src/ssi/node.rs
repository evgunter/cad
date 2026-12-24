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
use geom_core::k_stats::{Magnitude, decide_magnitude_reported};
use geom_core::{Band, Bounds, CertifiedBounds, Ends, Indeterminate, Interval, Margin, Vec3};

use super::enclose::{Box3, JetOrder, NurbsBoxes, Seat, UvWindow};
use super::exhaust::UvRect;
use super::residual::{ImplicitForm, Turns};

/// The most times a box `K` does not fit is cut to `K ∩ X` and read
/// again (D9, a fixed rule).
pub(crate) const KRAWCZYK_ROUNDS: u32 = 12;

/// The wall's chart as the node reading reads it: its jet over a closed
/// rectangle ([`NurbsBoxes::jet`]), off each span cell's Bernstein nets.
pub(crate) trait JetSource {
    /// [`NurbsBoxes::jet`].
    fn jet(&self, w: UvWindow, order: JetOrder) -> Option<SurfaceJet<Interval>>;

    /// The frame the wall is read in over `w` against a partner that
    /// `turns`, and [`Self::jet`] of the wall written in it
    /// ([`NurbsBoxes::seated_at`]).
    fn seated_jet(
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

    fn seated_jet(
        &self,
        turns: Turns,
        w: UvWindow,
        order: JetOrder,
    ) -> (Seat, Option<SurfaceJet<Interval>>) {
        let (seat, boxes) = self.seated_at(turns, w);
        (seat, boxes.jet(w, order))
    }
}

/// The wall's chart, read in interval arithmetic ([`JetSource`]).
pub(crate) type Jets<'a> = dyn JetSource + 'a;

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
/// their geometry; a plane's readings take the world's.
pub(crate) fn seated_jet<'p>(
    jets: &Jets<'_>,
    phi: &'p ImplicitForm,
    (u, v): (Interval, Interval),
    order: JetOrder,
) -> (SurfaceJet<Interval>, Cow<'p, ImplicitForm>) {
    match phi.turns_with().zip(window(u, v)) {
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
    /// The box's one zero of `∇φ`, its value decided past the band.
    Past,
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
/// ([`isolate`]): past the band, decided Zero as a touch or a node, or
/// not decided.
fn read_point(jets: &Jets<'_>, phi: &ImplicitForm, b: [Interval; 2], band: Band) -> Isolated {
    let at_mid = (mid(b[0]), mid(b[1]));
    let undecided = Isolated::Undecided(at_mid);
    let at = read(jets, phi, (b[0], b[1]), JetOrder::Second);
    if !at.value.is_certified() {
        return undecided;
    }
    let margin = match decide_magnitude_reported(
        NurbsSectionRead::CriticalValue,
        Margin::of(at.ceiling),
        band,
    ) {
        Ok((Magnitude::Zero, margin)) => margin,
        Ok((Magnitude::Positive, _)) => return Isolated::Past,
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
/// per metre, the box about a chain's end reaches that the node must
/// be read in for the end to be at it (D9): the carrier's end within
/// the band of the node, read on the box's own scale.
pub(crate) const NODE_END_SEED: f64 = 4.0;

/// How many parts along each axis the node box's `∇²φ` is read over
/// (D9, [`krawczyk_split`]): a node box may reach past the box the
/// march entered. One part passes every node, node-end and carry row
/// at the default ε and 1e-6, and each but the rim-arc carry row at
/// 1e-12, which runs past 900 s there as it does at eight parts, so
/// whether the parts earn their reads is
/// `work/sectarms/the-node-boxs-hessian-splits-no-longer-earn-their-reads`.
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

/// **The node box at a chain's end** (C2's node end), as its half-widths
/// along `u` and `v` about `end`, the chain's end on the wall's chart:
/// `unit` is each axis's chart units per metre, `domain` the wall's knot
/// rectangle, and `reach` how far the chain's end span reaches from
/// `end`, in metres.
///
/// - **The end is at the node:** the one zero of `∇φ` in the box of
///   [`NODE_END_SEED`] escalations about `end` is decided a node
///   ([`decide`]). A chain whose end stands farther than that from the
///   node, or at no node, has no node end.
/// - **The box is the node's:** [`NODE_BOX_REACH`] times `reach`, where
///   `reach` is at most [`NODE_BOX_REACH`] times the node's settle reach
///   `√(NODE_SETTLE_FLOOR·ε′/σ)` metres, `ε′` the band's escalation and
///   `σ` the least singular value of the node's Hessian in metres per
///   metre² (its form's Hessian over a bound on its gradient's length),
///   so `√(ε′/σ)` is C2's `√(εR)`. A march's settled samples stop where
///   `|∇φ|·d` reaches [`NODE_SETTLE_FLOOR`] of its tolerance
///   (`super::ends::Ends::enter`), within the settle reach of the node,
///   or at the box the march entered, whichever is farther; an end span
///   reaching past that is no node's, and the box is never wider than
///   [`NODE_BOX_REACH`]² settle reaches.
/// - **It holds the node alone:** read again over the whole box, its
///   one zero of `∇φ` is the node, and the box lies strictly inside
///   `domain`.
///
/// `None` wherever any of that is not proved.
///
/// [`NODE_BOX_REACH`]: super::certify::NODE_BOX_REACH
/// [`NODE_SETTLE_FLOOR`]: super::ends::NODE_SETTLE_FLOOR
pub(crate) fn node_box(
    jets: &Jets<'_>,
    phi: &ImplicitForm,
    (end, unit, domain, reach): ((f64, f64), (f64, f64), UvRect, f64),
    band: Band,
) -> Option<(f64, f64)> {
    let about = |(hu, hv): (f64, f64)| UvRect {
        u: (end.0 - hu, end.0 + hu),
        v: (end.1 - hv, end.1 + hv),
    };
    let inside = |r: UvRect| {
        domain.u.0 < r.u.0 && r.u.1 < domain.u.1 && domain.v.0 < r.v.0 && r.v.1 < domain.v.1
    };
    let seed = NODE_END_SEED * band.escalate();
    let seeded = about((seed * unit.0, seed * unit.1));
    if !inside(seeded) {
        return None;
    }
    let at = decide(jets, phi, seeded, band).filter(|d| d.kind == Kind::Node)?;
    let reach_cap = super::certify::NODE_BOX_REACH * settle_reach(jets, phi, &at, unit, band)?;
    if !(reach > 0.0 && reach <= reach_cap) {
        return None;
    }
    let metres = super::certify::NODE_BOX_REACH * reach;
    let half = (metres * unit.0, metres * unit.1);
    let held = about(half);
    (inside(held)
        && isolate_split(jets, phi, held, NODE_BOX_SPLITS, band)
            .decided()
            .is_some_and(|d| d.kind == Kind::Node))
    .then_some(half)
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
