#![allow(missing_docs, dead_code)]
//! **The root an edge's end owes a surface it ends on**, factored out,
//! and the window past it certified clear.
//!
//! An edge whose end lies on a curve where its own face and a face of
//! the other operand meet as a junction (both faces end on that curve)
//! meets the other face's carrier at that end with a root of order at
//! least the junction's contact. The root doors refuse there: a double
//! root reads as a graze or as no count. This door reads the end
//! instead, as the cone door reads its apex's double root
//! (`super::conic_quadric`'s deflated form and its spread):
//!
//! - **The composite.** The carrier, measured from the end into its
//!   span, composed with the surface's canonical form in its chart frame:
//!   a polynomial in the line's own parameter, or in the half angle
//!   `τ = tan(φ/2)` of a circle turned `φ` from the end, the circle then
//!   `X(τ)/W(τ)` with `W = 1 + τ²`. Its coefficients `c_j` are the
//!   composite's Taylor coefficients at the end.
//! - **The order** `m` is the least `j ≥ 1` whose coefficient decides
//!   nonzero, each read as the separation `c_j·L^j` its term makes over
//!   the window's local length `L`, over the form's gradient at the end
//!   (`EndRootRead::Order`). A coefficient decided Zero is a coincidence the
//!   door acts on, as the glue does (D10), and the walk steps past it; one
//!   in band refuses, and the walk never steps on it. Every coefficient
//!   decided Zero is the carrier lying on the surface.
//! - **The window** `[0, s_w]`, read against a pivot term `p ≥ m`,
//!   halved from `L` until the terms past `p` are at most half the `p`-th
//!   over it (`EndRootRead::Tail`), so the quotient
//!   `Q(s) = Σ_{j≥p} c_j s^{j−p}` keeps `c_p`'s sign there with
//!   `|Q| ≥ |c_p|/2`. A circle's `L` is a quarter turn at most
//!   (`EndRootRead::Run`); the window is the whole span only where
//!   `L` is the span's own and no halving was taken. The pivots are tried
//!   from `m` up and the first window that holds is taken: a higher one
//!   only where `c_m` is small against its tail, as near a point where
//!   the two carriers curve alike, whose quotient has a root of its own
//!   near the end that no window short of it holds clear at the band.
//! - **The spread.** The terms below the pivot are dropped and each is
//!   charged at its value plus the zero band's width at its power over
//!   `L`, the most a coefficient read at its value admits: `c₀` with the
//!   end decided on the surface, the Zeros the walk stepped past, and from
//!   `c_m` up to the pivot with no verdict read on them, so a small true
//!   coefficient cannot move a root out of what is charged. The roots in the window then lie where `s^p·|c_p|/2` does not
//!   exceed the charge, which must end strictly inside the window
//!   (`EndRootRead::Spread`). At the order's own pivot that is a
//!   double root's neighbourhood, `√(2ε/κ)` long and not `ε`, which no
//!   reading at the band shortens; at a higher pivot it also holds the
//!   quotient's roots near the end. The door returns the
//!   spread's length; what its roots are is the caller's to read (a
//!   junction reads the edge's side of the rim over it).
//! - **The window's far end** must stand definitely off the surface
//!   (`EndRootRead::WindowClear`, the linearized residual), so no root of
//!   the rest of the span sits within the band of where the window ends.
//!   The rest of the span is the root doors', unchanged.
//!
//! What it reads: a line or a circle against a plane, a cylinder wall, a
//! sphere, a cone or a torus. Anything else is [`EndRootRefusal::NoLane`].

use geom::{Curve3, Surface};
use geom_core::canonical_form::{FormTerm, Over, Powers};
use geom_core::k_stats::decide;
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use crate::pcurve_cache::projected::{Locus, Meters};

geom_core::decisions! {
    /// Whether a crossing beside an edge's end is the end's own.
    pub enum EndRootRead {
        /// The first power whose term leads at the end.
        Order,
        /// The crossings beside the end lie within the band of it.
        Spread,
        /// A circle's span is at most the quarter turn the window
        /// starts from.
        Run,
        /// The terms past the leading one are at most half of it.
        Tail,
        /// The window's far end is off the surface.
        WindowClear,
        /// The edge's circle is the rim it ends on.
        RimCarrier,
    }
}

/// Which end of the span the root sits at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanEnd {
    /// The span's first parameter.
    Start,
    /// Its last.
    End,
}

/// The window the door certified past the end: the carrier's parameter
/// where it ends, and the root's order at the end.
#[derive(Clone, Copy, Debug)]
pub struct EndWindow<T> {
    /// The carrier parameter at the window's far end, inside the span or
    /// at its other end.
    pub at: T,
    /// The window reaches the span's other end (`at` is it): the span holds
    /// no root but those within the spread of the end.
    pub whole: bool,
    /// The order of the end's root: the least coefficient decided nonzero.
    pub order: u32,
    /// The term the window was read against, the order or one past it:
    /// every term below it is dropped and charged.
    pub pivot: u32,
    /// How far from the end, in metres along the carrier at most, the
    /// roots the dropped terms can move may lie: the end's root and, at a
    /// pivot past the order, any root of the quotient near the end.
    pub spread: T,
}

/// Why the door read no window.
#[derive(Clone, Copy, Debug)]
pub enum EndRootRefusal {
    /// No lane for this carrier and surface kind.
    NoLane,
    /// A coefficient the order walk would step on read in band.
    Order(Indeterminate),
    /// The roots the dropped terms can move reach the window's far end.
    Spread(Option<Indeterminate>),
    /// Every coefficient decided Zero: the carrier lies on the surface.
    LiesOn,
    /// At no pivot does a window short of the halving budget hold the
    /// pivot's term against the rest, with its spread inside it and its far
    /// end clear: the order's own pivot's reading.
    Window(Option<Indeterminate>),
}

/// The halvings each of a window's two searches takes at most (against its
/// tail, and for a clear far end): a double's mantissa, past which a
/// halving moves the window's length by less than the start's own rounding.
///
/// **Part of the construction, and no cap** (`docs/DESIGN.md` `[failure]`):
/// a pivot that spends them gives way to the next, which reads another
/// window.
const HALVINGS: u32 = 52;

/// The halvings that close on a window's spread, as many as [`HALVINGS`].
/// A cap: the spread stands at the bracket's upper end, so a search cut
/// short leaves it wider and moves neither window nor pivot.
const SPREAD_HALVINGS: Cap = Cap::new(
    &Counted {
        name: "end_root_spread",
        unit: "halvings of an end root's spread",
    },
    52,
);

/// `Σ |c_j| s^j` over `js`.
fn abs_terms<T: Real>(a: &[T], js: impl Iterator<Item = usize>, s: T) -> T {
    js.fold(T::zero(), |acc, j| {
        acc + a.get(j).copied().unwrap_or_else(T::zero).abs() * pow(s, j)
    })
}

fn pow<T: Real>(s: T, j: usize) -> T {
    s.powi(i32::try_from(j).unwrap_or(i32::MAX))
}

/// The carrier from the end: its homogeneous point `X/W` as polynomials
/// in the local parameter, the local length the window starts from,
/// whether that run reaches the span's far end, and the map back to the
/// carrier's parameter.
pub(super) struct Local<T: Real> {
    x: [Powers<T>; 3],
    w: Powers<T>,
    run: T,
    covers: bool,
    t_other: T,
    kind: LocalKind,
    t_end: T,
    toward: T,
}

#[derive(Clone, Copy)]
enum LocalKind {
    Line,
    HalfAngle,
}

impl<T: Decide> Local<T> {
    /// The local parameter's top speed in metres: the carrier's own
    /// ([`geom::carrier_speed::speed_hi`]), twice it on a half angle,
    /// whose `dφ/dτ = 2/(1 + τ²)` is at most two.
    fn speed(&self, carrier: &Curve3<T>) -> Option<T> {
        let top = geom::carrier_speed::speed_hi(carrier)?;
        Some(match self.kind {
            LocalKind::Line => top,
            LocalKind::HalfAngle => top * T::from_f64(2.0),
        })
    }

    fn param(&self, s: T) -> T {
        match self.kind {
            LocalKind::Line => self.t_end + self.toward * s,
            LocalKind::HalfAngle => self.t_end + self.toward * T::from_f64(2.0) * s.atan(),
        }
    }
}

pub(super) fn local<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    end: SpanEnd,
) -> Option<Local<T>> {
    let (t_end, t_other, toward) = match end {
        SpanEnd::Start => (t0, t1, T::one()),
        SpanEnd::End => (t1, t0, -T::one()),
    };
    let span = (t_other - t_end).abs();
    match carrier {
        Curve3::Line(line) => {
            let p = line.origin + line.dir.get() * t_end;
            let d = line.dir.get() * toward;
            Some(Local {
                x: [(p.x, d.x), (p.y, d.y), (p.z, d.z)].map(|(p, d)| Powers(vec![p, d])),
                w: Powers(vec![T::one()]),
                run: span,
                covers: true,
                t_other,
                kind: LocalKind::Line,
                t_end,
                toward,
            })
        }
        Curve3::Circle(circle) => {
            let r = circle.radius();
            let (p, d) = carrier.ders1(t_end);
            // The unit radial at the end, read through the circle's own
            // axis: `d = r·(axis × radial)`, so `radial = (d × axis)/r`.
            let u = d.cross(circle.axis()) / r;
            let c = p - u * r;
            let v = d * (toward / r);
            // A quarter turn at most: the window lives near the end, and
            // the half angle stays at most one. A longer span is not
            // covered: the rest of it is the root doors'.
            let quarter = T::from_f64(core::f64::consts::FRAC_PI_2);
            let covers = matches!(
                geom_core::k_stats::prove(EndRootRead::Run, Margin::sign_of(quarter - span)),
                Ok(Sign::Positive | Sign::Zero)
            );
            let turned = if covers { span } else { quarter };
            let two = T::from_f64(2.0);
            let w = Powers(vec![T::one(), T::zero(), T::one()]);
            let coord = |ci: T, ui: T, vi: T| Powers(vec![ci + r * ui, two * r * vi, ci - r * ui]);
            Some(Local {
                x: [
                    coord(c.x, u.x, v.x),
                    coord(c.y, u.y, v.y),
                    coord(c.z, u.z, v.z),
                ],
                w,
                run: (turned / two).tan(),
                covers,
                t_other,
                kind: LocalKind::HalfAngle,
                t_end,
                toward,
            })
        }
        _ => None,
    }
}

/// The surface's canonical form composed along `local`, and its
/// gradient's norm at the end. A torus is posed at the end itself
/// ([`geom_core::canonical_form::CanonicalSurface::pose`]): the
/// coefficients are read there, and the end lies by the tube.
pub(super) fn composite<T: Decide>(
    surface: &Surface<T>,
    local: &Local<T>,
) -> Option<(Powers<T>, T)> {
    let meters = Meters::of(surface, Locus::Carrier, |x| x)?;
    // A sheet's form is its whole torus's, whose zeros are not all the
    // sheet's.
    if matches!(meters, Meters::Spindle { .. }) {
        return None;
    }
    let form = meters.form();
    let (o, e) = crate::pcurve_cache::projected::chart_frame(surface)?;
    let [x, y, z] = &local.x;
    let rel = [(x, o.x), (y, o.y), (z, o.z)].map(|(x, o)| x.minus(&local.w.scaled(o)));
    let [x, y, z] = e.map(|ei: Vec3<T>| {
        rel[0]
            .scaled(ei.x)
            .plus(&rel[1].scaled(ei.y))
            .plus(&rel[2].scaled(ei.z))
    });
    let (a, b, c) = (x.at(0), y.at(0), z.at(0));
    let middle = geom_core::interval::middle_of::<T>;
    let pose = form.pose([&[middle(a)], &[middle(b)], &[middle(c)]], &[1.0], middle);
    let (n, _) = form.along([&x, &y, &z], &Over(local.w.clone()), pose);
    let gradient = form.gradient(Vec3::new(a, b, c)).norm();
    Some((n, gradient))
}

/// **The window past the end of `[t0, t1]` the door certifies**: the
/// module docs' reading.
///
/// # Errors
///
/// [`EndRootRefusal`] naming why no window was read.
pub fn end_window<T: Decide>(
    carrier: &Curve3<T>,
    span: (T, T),
    end: SpanEnd,
    surface: &Surface<T>,
    band: Band,
) -> Result<EndWindow<T>, EndRootRefusal> {
    let local = local(carrier, span, end).ok_or(EndRootRefusal::NoLane)?;
    let speed = local.speed(carrier).ok_or(EndRootRefusal::NoLane)?;
    let (n, g) = composite(surface, &local).ok_or(EndRootRefusal::NoLane)?;
    let n = n.0;
    let run = local.run;
    // The order: the least `j ≥ 1` decided nonzero; a coefficient in band
    // stops the walk.
    let mut order = None;
    for (j, &c) in n.iter().enumerate().skip(1) {
        let term = c * pow(run, j);
        match decide(EndRootRead::Order, Margin::over_lever(term, g), band) {
            Ok(Sign::Positive | Sign::Negative) => {
                order = Some(j);
                break;
            }
            Ok(Sign::Zero) => {}
            Err(diag) => return Err(EndRootRefusal::Order(diag.erased())),
        }
    }
    let m = order.ok_or(EndRootRefusal::LiesOn)?;
    // Every term a window drops is charged at its value plus the zero
    // band's width at its power: the most a coefficient read at its value
    // admits, whatever verdict was read on it.
    let zero = band.zero_width().at::<T>();
    let charge: Vec<T> = n
        .iter()
        .enumerate()
        .map(|(j, c)| c.abs() + zero * g / pow(run, j))
        .collect();
    // The pivots from the order up; where none holds, the order's own
    // refusal is the door's.
    let read = |p: usize| {
        Pivot {
            n: &n,
            charge: &charge[..p],
            p,
        }
        .window(carrier, surface, &local, band)
        .map(|(at, whole, spread)| EndWindow {
            at,
            whole,
            order: u32::try_from(m).unwrap_or(u32::MAX),
            pivot: u32::try_from(p).unwrap_or(u32::MAX),
            spread: spread * speed,
        })
    };
    let refusal = match read(m) {
        Ok(window) => return Ok(window),
        Err(refusal) => refusal,
    };
    (m + 1..n.len()).find_map(|p| read(p).ok()).ok_or(refusal)
}

/// The window read against the composite's term `p`, every term below it
/// dropped and charged.
struct Pivot<'a, T> {
    n: &'a [T],
    charge: &'a [T],
    p: usize,
}

impl<T: Decide> Pivot<'_, T> {
    /// The window's far end as a carrier parameter, whether it is the
    /// whole span, and the spread in the local parameter.
    fn window(
        &self,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        local: &Local<T>,
        band: Band,
    ) -> Result<(T, bool, T), EndRootRefusal> {
        let (n, p) = (self.n, self.p);
        let lead = n[p].abs() * T::from_f64(0.5);
        // The window: the terms past `p` at most half the `p`-th.
        let mut s_w = local.run;
        let mut unhalved = true;
        let mut held = false;
        for _ in 0..HALVINGS {
            let tail =
                (p + 1..n.len()).fold(T::zero(), |acc, j| acc + n[j].abs() * pow(s_w, j - p));
            if geom_core::k_stats::prove(EndRootRead::Tail, Margin::sign_of(lead - tail))
                == Ok(Sign::Positive)
            {
                held = true;
                break;
            }
            s_w = s_w * T::from_f64(0.5);
            unhalved = false;
        }
        if !held {
            return Err(EndRootRefusal::Window(None));
        }
        // The charge below the pivot against the pivot's term. Its sign
        // changes once, from negative to positive: `excess(s) = s^p·(lead −
        // Σ_{j<p} charge_j·s^{j−p})` and every `s^{j−p}` falls as `s` grows.
        // So positive at `s` is positive past it, which the spread's
        // bisection below reads. The window is halved further until its far
        // end stands off the surface, the spread inside it.
        let excess = |s: T| lead * pow(s, p) - abs_terms(self.charge, 0..p, s);
        let mut in_band = None;
        for _ in 0..HALVINGS {
            if geom_core::k_stats::prove(EndRootRead::Spread, Margin::sign_of(excess(s_w)))
                != Ok(Sign::Positive)
            {
                return Err(EndRootRefusal::Spread(None));
            }
            // The window is the whole span exactly when its run is the
            // span's own, unhalved: its far end is then the span's other end.
            let whole = unhalved && local.covers;
            let at = if whole {
                local.t_other
            } else {
                local.param(s_w)
            };
            let far: Point3<T> = carrier.eval(at);
            match decide(
                EndRootRead::WindowClear,
                Margin::of(crate::implicit_residual(surface, far)),
                band,
            ) {
                Ok(Sign::Positive | Sign::Negative) => {
                    // The spread, bracketed from above: the least `s` the
                    // excess is proven positive at.
                    let (mut lo, mut hi) = (T::zero(), s_w);
                    for _ in 0..Allowed::fixed(SPREAD_HALVINGS).limit() {
                        let mid = geom_core::mid_param(lo, hi);
                        if geom_core::k_stats::prove(
                            EndRootRead::Spread,
                            Margin::sign_of(excess(mid)),
                        ) == Ok(Sign::Positive)
                        {
                            hi = mid;
                        } else {
                            lo = mid;
                        }
                    }
                    return Ok((at, whole, hi));
                }
                Ok(Sign::Zero) => {}
                // A nearer window may clear; the first reading in band is
                // the refusal's where none does.
                Err(diag) => {
                    in_band.get_or_insert(diag.erased());
                }
            }
            s_w = s_w * T::from_f64(0.5);
            unhalved = false;
        }
        Err(EndRootRefusal::Window(in_band))
    }
}

/// **Whether `carrier` is the circle of `radius` about `center` in the
/// plane normal to the unit `axis`**: a circle whose points a third of a
/// turn apart each lie on that circle, their distance from it decided
/// Zero (`EndRootRead::RimCarrier`), three points fixing a
/// circle. Any other carrier is not.
#[must_use]
pub fn is_the_circle<T: Decide>(
    carrier: &Curve3<T>,
    (center, axis, radius): (Point3<T>, Vec3<T>, T),
    band: Band,
) -> bool {
    let (Curve3::Circle(_), Some(period)) = (carrier, carrier.period()) else {
        return false;
    };
    let third = period.length() / T::from_f64(3.0);
    [T::zero(), third, third * T::from_f64(2.0)]
        .into_iter()
        .all(|t| {
            let w = carrier.eval(t) - center;
            let height = w.dot(axis);
            let radial = (w - axis * height).norm() - radius;
            decide(
                EndRootRead::RimCarrier,
                Margin::of((radial.powi(2) + height.powi(2)).sqrt()),
                band,
            ) == Ok(Sign::Zero)
        })
}

