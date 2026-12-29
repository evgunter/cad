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
//!   `|Q| ≥ |c_p|/2`. A circle's `L` is the lesser of its span and a
//!   quarter turn. The pivots are tried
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
//!   (`EndRootRead::Spread`, bracketed by a search). At the order's own pivot that is a
//!   double root's neighbourhood, `√(2ε/κ)` long and not `ε`, which no
//!   reading at the band shortens; at a higher pivot it also holds the
//!   quotient's roots near the end. The door returns the
//!   spread's length; what its roots are is the caller's to read (a
//!   junction reads the edge's side of the rim over it).
//! - **The window's far end** must stand definitely off the surface
//!   (`EndRootRead::WindowClear`, the linearized residual), so no root of
//!   the rest of the span sits within the band of where the window ends.
//!   The rest of the span is the root doors', unchanged.
//! - **Whether the window is the whole span** (`EndRootRead::Whole`) is
//!   asked once, of the window found: the length left of the span past it,
//!   against the band. What is left is within the band of a point decided
//!   off the surface, past the escalation, so it holds no root: a point of
//!   the surface moved by `d` has a linearized residual of at most
//!   `d + d²/2r`, `r` the surface's least radius (a sphere's or a wall's
//!   own, a torus's tube), and of at most `d` on a plane or a cone, where
//!   the residual is a distance's own.
//!
//! **What the steps of a search leave.** Which halving a search ends at,
//! and at which pivot, is a choice of lane, and a box may end at another than
//! a member of it. The window handed on is a window at every member, and need
//! not be the one that the member finds. So the steps leave nothing where no
//! member can refuse for that, and one reading of those that part the members
//! where one may: where what is left of the span past the run is itself not
//! decided ([`end_window`]). What the door refuses on is on the record: every
//! reading left undecided on the way there, at every pivot tried
//! ([`geom_core::k_stats::Wanting`]).
//!
//! `WindowClear` and `Whole` are on the record too, and they are readings of
//! whichever window the search ended at. *Not yet*: a question of the edge's
//! own in their place, which one window and another answer alike
//! (`work/leafrecord/a-box-and-its-member-may-halve-an-end-roots-window-differently.md`).
//!
//! What it reads: a line or a circle against a plane, a cylinder wall, a
//! sphere, a cone or a torus. Anything else is [`EndRootRefusal::NoLane`].

use geom::{Curve3, Surface};
use geom_core::SizedPass;
use geom_core::canonical_form::{FormTerm, Over, Powers};
use geom_core::k_stats::{OneSided, Wanting, decide, one_sided, prove_one_sided};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use crate::curve_pair::SpanEnd;
use crate::pcurve_cache::projected::{Locus, Meters};

geom_core::decisions! {
    /// Whether a crossing beside an edge's end is the end's own.
    pub enum EndRootRead {
        /// The first power whose term leads at the end.
        Order,
        /// The crossings beside the end lie within the band of it.
        Spread,
        /// The terms past the leading one are at most half of it.
        Tail,
        /// The window's far end is off the surface.
        WindowClear,
        /// Nothing of the span is left past the window.
        Whole,
    }
}

/// The window the door certified past the end: the carrier's parameter
/// where it ends, and the root's order at the end.
#[derive(Clone, Copy, Debug)]
pub struct EndWindow<T> {
    /// The carrier parameter at the window's far end, inside the span or
    /// at its other end.
    pub at: T,
    /// Nothing of the span is left past the window (`at` is the span's
    /// other end): the span holds no root but those within the spread of
    /// the end.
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
    /// At the order's own pivot the roots the dropped terms can move are not
    /// shown inside the window, and no later pivot has one: the first
    /// reading that any of them left undecided.
    Spread(Option<Indeterminate>),
    /// Every coefficient decided Zero: the carrier lies on the surface.
    LiesOn,
    /// Either no pivot has a window, the halvings running out at the order's
    /// own: the first reading that any of them left undecided. Or one has,
    /// and whether anything of the span is left past it is in band.
    Window(Option<Indeterminate>),
}

/// Why the searches at one pivot found no window. What they went without
/// is the door's to hold ([`Wanting`]), over every pivot it tries.
enum Unfound {
    /// The spread is not inside the window: the test that says so.
    Spread(Box<OneSided>),
    /// The halvings ran out.
    Window,
}

impl Unfound {
    /// The door's refusal, as the order's own pivot failed, resting on
    /// `wanting`: a decided `Spread` and the undecided tests go on the
    /// record.
    fn refused(self, wanting: Wanting) -> EndRootRefusal {
        match self {
            Self::Spread(read) => {
                if read.undecided().is_none() {
                    let _ = read.rests();
                }
                EndRootRefusal::Spread(wanting.rests())
            }
            Self::Window => EndRootRefusal::Window(wanting.rests()),
        }
    }
}

/// What a halving not shown leaves true, at each of the window's three tests.
const HALVED: &str = "the search halves on, and hands on only an end that was shown; a member may stop \
                      at another, and what parts them is kept for `end_window`";

/// Why the spread is bracketed from above by tests that may not be shown.
const BRACKET: &str = "a proof: the bracket's upper end is one where the excess is shown positive, at \
                       every member, and one not shown leaves it where it was";

/// Why the rest past the run may be asked beside the box's own.
const PAST_THE_RUN: &str = "a proof: decided, it is decided alike at each member that is shown the run, \
                            and undecided it leaves what parted them";

/// The halvings each of a window's two searches takes at most (against its
/// tail, and for a clear far end): a double's mantissa, past which a
/// halving moves the window's length by less than the start's own rounding.
///
/// A pivot that spends them gives way to the next, which reads another
/// window.
// work-bound: construction — the next pivot reads another window
const HALVINGS: u32 = 52;

/// The halvings that close on a window's spread, as many as [`HALVINGS`].
/// The spread is the bracket's upper end, so fewer of them would leave it
/// wider, and move neither window nor pivot.
// work-bound: unspendable — every halving is made, and how near the least spread the bracket's end stands turns on how many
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
/// in the local parameter, the local length the window starts from, the
/// carrier's parameter there and what the span holds past it, and the map
/// back to the carrier's parameter. The run, where it ends and what is past
/// it are three forms of one length, so that none is read as the difference
/// of two boxed ends.
pub(super) struct Local<T: Real> {
    x: [Powers<T>; 3],
    w: Powers<T>,
    run: T,
    /// The carrier's parameter at `run`: the span's other end, or a circle's
    /// quarter turn where that is nearer.
    ran_to: T,
    /// The parameter length of the span past `ran_to`: zero where the span
    /// is no longer than the run, which its own length says.
    beyond: T,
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
        SpanEnd::Stop => (t1, t0, -T::one()),
    };
    let span = (t1 - t0).abs();
    match carrier {
        Curve3::Line(line) => {
            let p = line.origin + line.dir.get() * t_end;
            let d = line.dir.get() * toward;
            Some(Local {
                x: [(p.x, d.x), (p.y, d.y), (p.z, d.z)].map(|(p, d)| Powers(vec![p, d])),
                w: Powers(vec![T::one()]),
                run: span,
                ran_to: t_other,
                beyond: T::zero(),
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
            // the half angle stays at most one. The rest of a longer span
            // is the root doors'.
            let quarter = T::from_f64(core::f64::consts::FRAC_PI_2);
            let turned = span.min(quarter);
            // The nearer of the two ends, each read off the end alone.
            let ran_to = match end {
                SpanEnd::Start => t_other.min(t_end + quarter),
                SpanEnd::Stop => t_other.max(t_end - quarter),
            };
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
                ran_to,
                beyond: (span - quarter).max(T::zero()),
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
    // sheet's, and an elliptic cylinder's is its round image's, whose
    // gradient is not the wall's.
    if matches!(meters, Meters::Spindle { .. } | Meters::Elliptic { .. }) {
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
    // refusal is the door's, and rests on what every one of them went
    // without.
    let mut wanting = Wanting::default();
    let mut parted = Wanting::default();
    let mut read = |p: usize| {
        Pivot {
            n: &n,
            charge: &charge[..p],
            p,
        }
        .window(carrier, surface, &local, band, (&mut wanting, &mut parted))
        .map(|found| (p, found))
    };
    let (p, found) = match read(m) {
        Ok(found) => found,
        Err(unfound) => match (m + 1..n.len()).find_map(|p| read(p).ok()) {
            Some(found) => found,
            None => return Err(unfound.refused(wanting)),
        },
    };
    let _ = found.clear.rests();
    let (far, t_other) = match end {
        SpanEnd::Start => (crate::curve_pair::SpanEnd::Stop, span.1),
        SpanEnd::Stop => (crate::curve_pair::SpanEnd::Start, span.0),
    };
    let whole_span = crate::curve_pair::Span::new(carrier, span);
    let left = if found.halved {
        whole_span.end_gap(found.at, far, crate::curve_pair::GapMeter::Within)
    } else {
        Margin::metered_sup(local.beyond, whole_span.speed_sup())
    };
    let whole = match decide(EndRootRead::Whole, left, band) {
        Ok(sign) => sign != Sign::Positive,
        Err(diag) => return Err(EndRootRefusal::Window(Some(diag.erased()))),
    };
    // A member may have found another window, and asks `Whole` of another rest.
    // One shown the whole run asks it of what is past the run, and refuses where
    // that is in band, so it is read here. A window short of the run, a halved
    // one or one at an earlier pivot, leaves a share of the run itself: that is
    // long against the band, and decided. No proof bounds that share from below:
    // `a_window_over_a_box_is_refused_at_no_member` draws for it.
    if found.halved {
        let past_the_run = Margin::metered_sup(local.beyond, whole_span.speed_sup());
        let least = one_sided(EndRootRead::Whole, past_the_run, band, PAST_THE_RUN);
        if least.prunes(SizedPass::AnySign).is_none() {
            let _ = parted.rests();
        }
    }
    Ok(EndWindow {
        at: if whole { t_other } else { found.at },
        whole,
        order: u32::try_from(m).unwrap_or(u32::MAX),
        pivot: u32::try_from(p).unwrap_or(u32::MAX),
        spread: found.spread * speed,
    })
}

/// What a pivot's searches found.
struct Found<T> {
    /// The window's far end, a carrier parameter.
    at: T,
    /// It is short of the run the search started from.
    halved: bool,
    /// The spread, in the local parameter.
    spread: T,
    /// The reading that put `at` off the surface.
    clear: OneSided,
}

/// The window read against the composite's term `p`, every term below it
/// dropped and charged.
struct Pivot<'a, T> {
    n: &'a [T],
    charge: &'a [T],
    p: usize,
}

impl<T: Decide> Pivot<'_, T> {
    /// The window and its spread, each search's own tests off the record:
    /// those it could not decide go to `wanting`. Those that some members of a
    /// box may show go to `parted` as well: such a member ends at another window,
    /// and what is left of the span past it is another question.
    fn window(
        &self,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        local: &Local<T>,
        band: Band,
        (wanting, parted): (&mut Wanting, &mut Wanting),
    ) -> Result<Found<T>, Unfound> {
        let (n, p) = (self.n, self.p);
        let lead = n[p].abs() * T::from_f64(0.5);
        // The window: the terms past `p` at most half the `p`-th.
        let mut s_w = local.run;
        let mut halved = false;
        let mut held = false;
        for _ in 0..HALVINGS {
            let tail =
                (p + 1..n.len()).fold(T::zero(), |acc, j| acc + n[j].abs() * pow(s_w, j - p));
            let read = prove_one_sided(EndRootRead::Tail, Margin::sign_of(lead - tail), HALVED);
            if read.answers_among(SizedPass::Positive, parted).is_some() {
                held = true;
                break;
            }
            wanting.note(&read);
            s_w = s_w * T::from_f64(0.5);
            halved = true;
        }
        if !held {
            return Err(Unfound::Window);
        }
        // The charge below the pivot against the pivot's term. Its sign
        // changes once, from negative to positive: `excess(s) = s^p·(lead −
        // Σ_{j<p} charge_j·s^{j−p})` and every `s^{j−p}` falls as `s` grows.
        // So positive at `s` is positive past it, which the spread's
        // bisection below reads. The window is halved further until its far
        // end stands off the surface, the spread inside it.
        let spread = |s: T, why| {
            let excess = lead * pow(s, p) - abs_terms(self.charge, 0..p, s);
            prove_one_sided(EndRootRead::Spread, Margin::sign_of(excess), why)
        };
        for _ in 0..HALVINGS {
            let inside = spread(s_w, HALVED);
            if inside.answers_among(SizedPass::Positive, parted).is_none() {
                wanting.note(&inside);
                return Err(Unfound::Spread(Box::new(inside)));
            }
            let at = if halved {
                local.param(s_w)
            } else {
                local.ran_to
            };
            let far: Point3<T> = carrier.eval(at);
            let clear = one_sided(
                EndRootRead::WindowClear,
                Margin::of(crate::implicit::search_residual(surface, far)),
                band,
                HALVED,
            );
            if clear.answers_among(SizedPass::NonZero, parted).is_some() {
                // The spread, bracketed from above: the least `s` the
                // excess is proven positive at.
                let (mut lo, mut hi) = (T::zero(), s_w);
                for _ in 0..Allowed::fixed(SPREAD_HALVINGS).limit() {
                    let mid = geom_core::mid_param(lo, hi);
                    if spread(mid, BRACKET).prunes(SizedPass::Positive).is_some() {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                return Ok(Found {
                    at,
                    halved,
                    spread: hi,
                    clear,
                });
            }
            // A nearer window may clear.
            wanting.note(&clear);
            s_w = s_w * T::from_f64(0.5);
            halved = true;
        }
        Err(Unfound::Window)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    //! The rows read the elbow's own geometry: a pipe `x² + y² = 1` along
    //! `z ≤ 2`, and the bend that leaves its cap `z = 2` G1, the torus
    //! about the line `x = 3, z = 2` (along `y`) with `R = 3`, `r = 1`.
    use super::*;
    use geom_core::{Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn bend() -> Surface<f64> {
        super::super::conic_oracle::torus(
            Point3::new(3.0, 0.0, 2.0),
            Vec3::new(0.0, 1.0, 0.0),
            3.0,
            1.0,
            geom_core::Tol::witness(),
        )
    }

    fn pipe() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    /// The pipe's ruling through the rim point at angle `theta`, from
    /// `z = 0` up to the rim: its end is the span's.
    fn ruling(theta: f64) -> Curve3<f64> {
        Curve3::Line(geom::Line {
            origin: Point3::new(theta.cos(), theta.sin(), 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        })
    }

    /// **A composite over its gradient is a distance, or there is none**: a
    /// ruling's length off each analytic surface by a ten-thousandth, square to
    /// it, reads that length to first order. An elliptic wall has no composite
    /// here, since the form its chart is read by is another wall's.
    ///
    /// Mutant: the elliptic wall's arm left out, which reads its round image's
    /// form in the wall's own frame.
    #[test]
    fn a_composite_over_its_gradient_is_a_distance_or_there_is_none() {
        let frame = geom::Frame::new(
            Point3::new(0.1, -0.2, 0.3),
            Vec3::new(1.0, 2.0, 2.0) / 3.0,
            Vec3::new(2.0, 1.0, -2.0) / 3.0,
        );
        let tol = geom_core::Tol::witness();
        let radius = |r| geom::Radius::fixture(r, tol);
        let mut read = Vec::new();
        for surface in [
            Surface::Plane { frame },
            Surface::Cylinder {
                frame,
                radius: radius(0.7),
            },
            Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::new(radius(0.7), radius(0.3)),
            },
            Surface::Sphere {
                frame,
                radius: radius(0.7),
            },
            Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::fixture_half_angle(0.4),
            )),
        ] {
            let (on, n) = (surface.eval(0.6, 0.5), surface.normal(0.6, 0.5));
            let off = 1e-4;
            let across = n.orthonormal_basis().0;
            let line = Curve3::Line(geom::Line {
                origin: on + n * off,
                dir: geom_core::UnitVec3::along(across),
            });
            let at_end = super::local(&line, (0.0, 1.0), SpanEnd::Start).unwrap();
            let Some((form, gradient)) = super::composite(&surface, &at_end) else {
                continue;
            };
            let d = form.at(0).abs() / gradient;
            assert!((d - off).abs() < 1e-3 * off, "{:?}: {d:e}", surface.kind());
            read.push(surface.kind());
        }
        use geom::SurfaceKind as K;
        assert_eq!(read, [K::Plane, K::Cylinder, K::Sphere, K::Cone]);
    }

    /// A ruling ending on the rim away from the bend's neutral points is
    /// a double root: the junction's contact, and its curvature apart.
    #[test]
    fn a_ruling_ending_on_the_rim_is_a_double_root() {
        let w = end_window(&ruling(0.0), (0.0, 2.0), SpanEnd::Stop, &bend(), band())
            .expect("a window past the rim end");
        assert_eq!(w.order, 2, "the junction's double root");
        assert!(
            w.whole,
            "the bend meets the ruling's carrier again only past the span"
        );
    }

    /// **A root of the rest of the span is not covered over.** A pipe
    /// longer than `√12` has its ruling meet the bend's carrier again
    /// inside the span, at `z = 2 − √12`: the window ends short of it,
    /// so the root is the root doors' to find and place.
    #[test]
    fn a_long_rulings_second_root_lies_past_the_window() {
        let w = end_window(&ruling(0.0), (-2.0, 2.0), SpanEnd::Stop, &bend(), band())
            .expect("a window past the rim end");
        let second = 2.0 - 12.0_f64.sqrt();
        assert_eq!(w.order, 2);
        assert!(!w.whole, "the window is not the span");
        assert!(
            w.at > second && w.at < 2.0,
            "window to {} keeps {second} out",
            w.at
        );
    }

    /// **At a neutral point the order steps past the Zeros.** Through
    /// `(0, 1, 2)` the bend's distance from the ruling is
    /// `(√(9 + s²) − 3)² ≈ s⁴/36`: the quadratic and cubic terms decide
    /// Zero and the quartic decides the order.
    #[test]
    fn a_ruling_ending_at_a_neutral_point_is_a_fourth_order_root() {
        let w = end_window(
            &ruling(core::f64::consts::FRAC_PI_2),
            (0.0, 2.0),
            SpanEnd::Stop,
            &bend(),
            band(),
        )
        .expect("a window past the neutral point");
        assert_eq!(w.order, 4, "the quartic decides");
    }

    /// **A quadratic term in band refuses; the walk never steps on it.**
    /// The ruling turned off the neutral point by `δ` meets a relative
    /// curvature `κ ≈ δ/3`, whose quadratic term separates the two by
    /// `κ·L²/2 = (2/3)·δ` over the span `L = 2`; `δ` puts that mid-band.
    #[test]
    fn a_ruling_whose_quadratic_term_is_in_band_refuses() {
        let b = band();
        let delta = 1.5 * 0.5 * (b.zero() + b.escalate());
        let got = end_window(
            &ruling(core::f64::consts::FRAC_PI_2 - delta),
            (0.0, 2.0),
            SpanEnd::Stop,
            &bend(),
            b,
        );
        assert!(
            matches!(got, Err(EndRootRefusal::Order(_))),
            "in band at δ = {delta}: {got:?}"
        );
    }

    /// The bend's sweep arc from the rim point `(1, 0, 2)`, a quarter
    /// turn about the bend's axis, against the pipe: a double root.
    #[test]
    fn an_arc_leaving_the_rim_is_a_double_root_on_the_pipe() {
        let arc = Curve3::circle(
            Point3::new(3.0, 0.0, 2.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(2.0),
            Vec3::new(-1.0, 0.0, 0.0),
        );
        let w = end_window(
            &arc,
            (0.0, core::f64::consts::FRAC_PI_2),
            SpanEnd::Start,
            &pipe(),
            band(),
        )
        .expect("a window past the rim end");
        assert_eq!(w.order, 2);
        assert!(w.at > 0.0, "past the end: {}", w.at);
    }

    /// **A circle past a quarter turn is not read whole.** The arc
    /// leaves the pipe's rim point `(1, 0, 2)` tangent to the wall and
    /// meets the wall again at `φ = acos(−1/3)`, past a quarter turn and
    /// inside its span: the window stops short of the span's end, so that
    /// root is the root doors' to find.
    #[test]
    fn an_arc_past_a_quarter_turn_is_not_read_whole() {
        let arc = Curve3::circle(
            Point3::new(-0.5, 0.0, 2.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(1.5),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let second = (-1.0_f64 / 3.0).acos();
        let w = end_window(&arc, (0.0, 2.2), SpanEnd::Start, &pipe(), band())
            .expect("a window past the end");
        assert!(!w.whole, "a span with a second root at {second}: {w:?}");
        assert!(w.at < second, "the window keeps {second} out: {w:?}");
    }

    /// The same inside the wall: a circle of radius 1.4 tangent to it
    /// along a ruling crosses it again at `acos(−0.6/1.4)`, inside a span
    /// of 2.5.
    #[test]
    fn an_arc_inside_the_wall_past_a_quarter_turn_is_not_read_whole() {
        let rho = 1.4;
        let arc = Curve3::circle(
            Point3::new(1.0 - rho, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            geom_core::Size::fixture(rho),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let cross = ((rho - 2.0) / rho).acos();
        let w = end_window(&arc, (0.0, 2.5), SpanEnd::Start, &pipe(), band())
            .expect("a window past the end");
        assert!(
            !w.whole && w.at < cross,
            "the arc crosses the wall at {cross}: {w:?}"
        );
    }

    /// A unit ball's meridian leaving the unit wall about its axis, from the
    /// circle the two touch along, with the wall.
    fn meridian<T: Decide>() -> (Curve3<T>, Surface<T>) {
        let arc = Curve3::circle(
            Point3::origin(),
            Vec3::new(T::zero(), -T::one(), T::zero()),
            geom_core::Size::fixture(T::one()),
            Vec3::unit_x(),
        );
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(T::one(), geom_core::Tol::witness()),
        };
        (arc, wall)
    }

    /// **The searches leave nothing, and a quarter turn is whole over a box
    /// as at its value**: a ball's quarter meridian on its wall, read past its
    /// start at `f64` and at `Interval`. One order, one far end and one
    /// answer on the span, the same verdicts in both lanes and nothing open.
    /// Red where a halving is recorded, or where whether the window is the
    /// span is asked at zero and not at the band, or of the ends' difference.
    #[test]
    fn a_quarter_arcs_window_is_whole_by_one_record_in_both_lanes() {
        use geom_core::{Interval, k_stats::Bracket};
        fn read<T: Decide>(quarter: T, end: SpanEnd) -> (bool, geom_core::k_stats::Recorded) {
            let (arc, wall) = meridian();
            let log = Bracket::open();
            let window = end_window(&arc, (T::zero(), quarter), end, &wall, band());
            (window.expect("a window").whole, log.finish())
        }
        let quarter = core::f64::consts::FRAC_PI_2;
        let (whole, value) = read(quarter, SpanEnd::Start);
        assert!(whole, "nothing of the quarter turn is left");
        assert_eq!(
            value
                .verdicts
                .iter()
                .map(|v| v.predicate)
                .collect::<Vec<_>>(),
            [
                EndRootRead::Order,
                EndRootRead::Order,
                EndRootRead::WindowClear,
                EndRootRead::Whole
            ]
            .map(EndRootRead::erased),
            "one reading of each question, and the order's walk"
        );
        for spread in [0.0, 1e-13] {
            let boxed = Interval::from_bounds(quarter - spread, quarter + spread);
            let (whole, over) = read(boxed, SpanEnd::Start);
            assert!(whole, "over a box of {spread}");
            assert!(over.escalations.is_empty(), "{:?}", over.escalations);
            assert_eq!(over.verdicts, value.verdicts, "over a box of {spread}");
        }
        // A span short of a quarter turn is its own run, however wide its
        // box: nothing is left, and not the difference of two enclosures.
        let (whole, over) = read(
            Interval::from_bounds(1.0 - 1e-6, 1.0 + 1e-6),
            SpanEnd::Start,
        );
        assert!(
            whole && over.escalations.is_empty(),
            "{:?}",
            over.escalations
        );
    }

    /// **What a search refuses on is on the record**: a flare's arc leaving a
    /// wall it touches, the two radii boxed apart, so that whether the arc
    /// starts on the wall is known to the box's width alone. Each refusal
    /// that hands back an undecided reading has put that reading on the
    /// record, and each window leaves none. Red where a refusal's reading
    /// stays off it, or where a search that goes on records what it went
    /// without.
    #[test]
    fn a_search_records_what_it_refuses_on_and_nothing_else() {
        use geom_core::{Interval, k_stats::Bracket};
        let boxed = |x: f64, w: f64| Interval::from_bounds(x * (1.0 - w), x * (1.0 + w));
        let (mut windows, mut spreads) = (0, 0);
        for rho in [0.1, 0.3, 1.0, 3.0, 10.0] {
            for turn in [0.05, 0.2, 0.8, 1.5] {
                for width in [0.0, 1e-7, 1e-5, 1e-3] {
                    let (r, rho) = (boxed(1.0, width), boxed(rho, width));
                    let zero = Interval::zero();
                    let arc = Curve3::circle(
                        Point3::new(r + rho, zero, zero),
                        Vec3::unit_y(),
                        geom_core::Size::fixture(rho),
                        -Vec3::unit_x(),
                    );
                    let wall = Surface::Cylinder {
                        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    };
                    let log = Bracket::open();
                    let span = (zero, Interval::from_f64(turn));
                    let read = end_window(&arc, span, SpanEnd::Start, &wall, band());
                    let on_record: Vec<_> =
                        log.finish().escalations.iter().map(|e| e.source).collect();
                    let what = format!("ρ {rho:?}, turn {turn}, width {width}");
                    match read {
                        Ok(_) => {
                            windows += 1;
                            assert!(on_record.is_empty(), "{what}: {on_record:?}");
                        }
                        Err(
                            EndRootRefusal::Order(diag)
                            | EndRootRefusal::Spread(Some(diag))
                            | EndRootRefusal::Window(Some(diag)),
                        ) => {
                            spreads += usize::from(diag.predicate == EndRootRead::Spread.erased());
                            assert_eq!(on_record, [diag], "{what}");
                        }
                        Err(EndRootRefusal::Spread(None) | EndRootRefusal::Window(None)) => {
                            assert!(on_record.is_empty(), "{what}: {on_record:?}");
                        }
                        Err(other) => panic!("{what}: {other:?}"),
                    }
                }
            }
        }
        assert!(
            windows > 0 && spreads > 0,
            "{windows} windows, {spreads} spreads"
        );
    }

    /// **A refusal rests on every step that sent it there**: a short ruling
    /// near an elbow's neutral point. Its first window ends in band of the
    /// surface, the next halving's spread is decided outside, and no later
    /// pivot has a window. So the refusal hands back the far end's reading,
    /// and it is on the record. Red where the last step alone speaks.
    #[test]
    fn a_refusal_hands_back_the_reading_an_earlier_step_left_undecided() {
        let b = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let (r, rest, azimuth, length) = (
            0.06690805848960432,
            0.4515079078565338,
            1.5712479065321854,
            0.008112871821107098,
        );
        let ruling = Curve3::Line(geom::Line {
            origin: Point3::new(r * f64::cos(azimuth), r * f64::sin(azimuth), 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let elbow = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(r + rest, 0.0, length),
                Vec3::unit_y(),
                Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(r + rest, r, Tol::witness()),
        };
        let log = geom_core::k_stats::Bracket::open();
        let read = end_window(&ruling, (0.0, length), SpanEnd::Stop, &elbow, b);
        let log = log.finish();
        let Err(EndRootRefusal::Spread(Some(diag))) = read else {
            panic!("the spread refuses on an undecided reading: {read:?}");
        };
        assert_eq!(diag.predicate, EndRootRead::WindowClear.erased());
        assert_eq!(
            log.escalations.iter().map(|e| e.source).collect::<Vec<_>>(),
            [diag]
        );
    }

    /// **A pivot that fails before a later one answers leaves nothing**: the
    /// ruling `√ε/3` off the neutral point, its order two and its window the
    /// quartic's. The record is the order's walk and the window found. Red
    /// where the first pivot's failed reading is on it.
    #[test]
    fn a_pivot_that_fails_before_one_answers_leaves_nothing() {
        let b = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let c = ruling(core::f64::consts::FRAC_PI_2 - 1e-9_f64.sqrt() / 3.0);
        let log = geom_core::k_stats::Bracket::open();
        let w = end_window(&c, (0.0, 2.0), SpanEnd::Stop, &bend(), b).expect("a window");
        let log = log.finish();
        assert!(w.order == 2 && w.pivot == 4, "{w:?}");
        assert!(log.escalations.is_empty(), "{:?}", log.escalations);
        assert_eq!(
            log.verdicts.iter().map(|v| v.predicate).collect::<Vec<_>>(),
            [
                EndRootRead::Order,
                EndRootRead::Order,
                EndRootRead::WindowClear,
                EndRootRead::Whole
            ]
            .map(EndRootRead::erased)
        );
    }

    /// **What is left of a span past its window is read against the band**:
    /// the meridian run past a quarter turn by a length under the band's
    /// zero, between the two, and past the escalation. Whole, refused in
    /// band, and not whole.
    #[test]
    fn what_is_left_past_a_window_is_read_against_the_band() {
        let b = band();
        let (arc, wall) = meridian();
        let read = |past: f64| {
            let span = (0.0, core::f64::consts::FRAC_PI_2 + past);
            end_window(&arc, span, SpanEnd::Start, &wall, b)
        };
        let under = read(0.5 * b.zero()).expect("a window");
        assert!(under.whole, "{under:?}");
        assert_eq!(
            under.at,
            core::f64::consts::FRAC_PI_2 + 0.5 * b.zero(),
            "a whole window ends at the span's other end"
        );
        let between = read(0.5 * (b.zero() + b.escalate()));
        assert!(
            matches!(&between, Err(EndRootRefusal::Window(Some(d)))
                if d.predicate == EndRootRead::Whole.erased()),
            "{between:?}"
        );
        let past = read(3.0 * b.escalate()).expect("a window");
        assert!(!past.whole, "{past:?}");
    }

    /// **The order walk decides `c₁`**: an edge crossing the wall square
    /// at its end is a simple root, never stepped past.
    #[test]
    fn a_transverse_end_is_a_simple_root() {
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(0.0, 0.0, 1.0),
            dir: geom_core::UnitVec3::exact_x(),
        });
        let w = end_window(&line, (0.0, 1.0), SpanEnd::Stop, &pipe(), band())
            .expect("a window past the end");
        assert_eq!(w.order, 1, "{w:?}");
    }

    /// The spread a pivot `p` reads, solved here: where `|c_p|·σ^p/2`
    /// meets every term below it charged at its value plus the zero band's
    /// width at its power over the run `L = 2`. The coefficients are the
    /// door's own; the charges are this solve's.
    fn spread_at_pivot(c: &Curve3<f64>, b: Band, p: usize) -> f64 {
        let local = local(c, (0.0, 2.0), SpanEnd::Stop).unwrap();
        let (n, g) = composite(&bend(), &local).unwrap();
        let charge = |s: f64| -> f64 {
            (0..p)
                .map(|j| (n.at(j).abs() + b.zero() * g / 2.0_f64.powi(j as i32)) * s.powi(j as i32))
                .sum()
        };
        let (mut lo, mut hi) = (0.0_f64, 2.0_f64);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if 0.5 * n.at(p).abs() * mid.powi(p as i32) > charge(mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        hi
    }

    /// **The spread is where the pivot's half term meets the charge**: at
    /// the neutral point (order 4, `c₁…c₃` decided Zero) and at `δ = √ε/3`
    /// off it (order 2, pivot 4, `c₂` a part in 10⁴ of its value above its
    /// width at `ε = 1e-9`).
    #[test]
    fn the_spread_meets_the_charge_at_each_dropped_power() {
        let b = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        for (delta, order) in [(0.0, 4), (1e-9_f64.sqrt() / 3.0, 2)] {
            let c = ruling(core::f64::consts::FRAC_PI_2 - delta);
            let w = end_window(&c, (0.0, 2.0), SpanEnd::Stop, &bend(), b).expect("a window");
            assert!(
                w.order == order && w.pivot == 4,
                "δ {delta:e}: the quartic's pivot: {w:?}"
            );
            let want = spread_at_pivot(&c, b, 4);
            assert!(
                (w.spread - want).abs() <= 1e-9 * want,
                "δ {delta:e}: spread {} against {want}",
                w.spread
            );
        }
    }

    /// The ruling turned `δ` off the neutral point meets the bend's
    /// carrier again `√(12·sin δ)` below the rim: there
    /// `√((3 − sin δ)² + s²) = 3 + sin δ`.
    fn near_root(delta: f64) -> f64 {
        (12.0 * delta.sin()).sqrt()
    }

    /// **Every root in the window lies within the spread.** Off the
    /// neutral point by `δ` the quotient after the end's double root has a
    /// root of its own at [`near_root`], and between the two the ruling
    /// stands at most `δ²/2` off the bend: below `δ ≈ √(2Kε)` no window
    /// short of it clears the band. So the window holds it inside its
    /// spread or ends short of it, at every `δ`, which a charge too small
    /// for the terms it drops breaks: the spread then ends short of a
    /// root the window holds. Across the belt the window pivots on the
    /// quartic and holds the whole span; well past it the order's own
    /// window holds and stops short of the near root, the root doors'. At
    /// `ε` = 1e-6, 1e-9 and 1e-12, `δ` in band units.
    #[test]
    fn every_root_in_the_window_lies_within_the_spread() {
        for eps in [1e-6, 1e-9, 1e-12] {
            let b = Band::linear_at(Tol::witness(), eps).unwrap();
            let root_eps = eps.sqrt();
            let quartic = [
                3.0 * b.escalate(),
                30.0 * b.escalate(),
                0.1 * root_eps,
                root_eps,
            ];
            let scan = [
                3.0 * root_eps,
                5.0 * root_eps,
                10.0 * root_eps,
                100.0 * root_eps,
            ];
            for delta in quartic.into_iter().chain(scan) {
                let what = format!("ε {eps:e}, δ {delta:e}");
                let w = end_window(
                    &ruling(core::f64::consts::FRAC_PI_2 - delta),
                    (0.0, 2.0),
                    SpanEnd::Stop,
                    &bend(),
                    b,
                )
                .unwrap_or_else(|e| panic!("{what}: a window: {e:?}"));
                assert_eq!(w.order, 2, "{what}: the end's root is double");
                let root = near_root(delta);
                assert!(
                    root < w.spread || root > 2.0 - w.at,
                    "{what}: the near root at {root} lies in the window past its spread: {w:?}"
                );
                if quartic.contains(&delta) {
                    assert!(
                        w.pivot == 4 && w.whole && root < w.spread,
                        "{what}: the quartic holds the whole span, the near root in the spread: {w:?}"
                    );
                }
                if delta == 100.0 * root_eps {
                    assert!(
                        w.pivot == 2 && root > 2.0 - w.at,
                        "{what}: the order's window stops short of the near root: {w:?}"
                    );
                }
            }
        }
    }

    /// An end on a thin ring is posed by its tube: on 100 m by 0.1 m the
    /// constant term rounds under 1e-12 there, and past 1e-6 by the centre.
    #[test]
    fn an_end_on_a_thin_ring_is_posed_by_its_tube() {
        use geom_core::test_support::RawEnds as _;
        let (big, r) = (100.0, 0.1);
        let frame = geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let ring: Surface<geom_core::Interval> = Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
        }
        .fixture_at(geom_core::lift::Embed);
        let line: Curve3<geom_core::Interval> = Curve3::Line(geom::Line {
            origin: Point3::new(big + 0.6 * r, 0.0, 0.8 * r),
            dir: geom_core::UnitVec3::along(Vec3::new(0.3, 0.5, -0.4)),
        })
        .fixture_at(geom_core::lift::Embed);
        let span = [0.0, 0.05].map(geom_core::Interval::from_f64).into();
        let local = local(&line, span, SpanEnd::Start).unwrap();
        let (n, _) = composite(&ring, &local).unwrap();
        let c0 = n.at(0);
        assert!(c0.hi() - c0.lo() < 1e-10, "{c0:?}");
    }

    /// A carrier the door has no lane for.
    #[test]
    fn an_ellipse_has_no_lane() {
        let e = Curve3::ellipse(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
        .unwrap();
        assert!(matches!(
            end_window(&e, (0.0, 1.0), SpanEnd::Start, &pipe(), band()),
            Err(EndRootRefusal::NoLane)
        ));
    }

    /// **A window over a box is refused at no member**: a pipe's ruling up to an
    /// elbow's bend, drawn about the neutral azimuth, where a box takes a later
    /// pivot than its member and the wider window, about where the window stops
    /// being the whole run, and anywhere. The windows need not be one, nor what is
    /// left past them.
    #[test]
    fn a_window_over_a_box_is_refused_at_no_member() {
        use geom_core::Interval;
        use geom_core::test_support::members::{Draw, Tally, trial};
        let tol = Tol::witness();
        fn read<T: Decide>(azimuth: T, long: T) -> Option<()> {
            let f = T::from_f64;
            let ruling = Curve3::Line(geom::Line {
                origin: Point3::new(azimuth.cos(), azimuth.sin(), T::zero()),
                dir: geom_core::UnitVec3::exact_z(),
            });
            let bend = Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(f(3.0), f(0.0), f(2.0)),
                    Vec3::unit_y(),
                    Vec3::unit_x(),
                ),
                ring: geom::RingTorus::fixture(f(3.0), f(1.0), Tol::witness()),
            };
            let b = Band::linear(Tol::witness()).unwrap();
            end_window(&ruling, (f(2.0) - long, f(2.0)), SpanEnd::Stop, &bend, b)
                .ok()
                .map(|_| ())
        }
        let mut draw = Draw(0x0a11);
        let unit = |draw: &mut Draw| f64::from(u32::try_from(draw.word() % 100_000).unwrap()) / 1e5;
        let mut tally = Tally::default();
        for _ in 0..600 {
            let quarter = core::f64::consts::FRAC_PI_2;
            let (azimuth, long) = match draw.pick(&[0, 1, 2]) {
                0 => (
                    quarter + draw.pick(&[1.0, -1.0]) * 10f64.powf(-6.0 + 6.0 * unit(&mut draw)),
                    2.0 * unit(&mut draw) + 0.1,
                ),
                1 => (0.3, 2.394 + (unit(&mut draw) - 0.5) * 1e-2),
                _ => (unit(&mut draw) * 3.0, 0.05 + 3.5 * unit(&mut draw)),
            };
            let half = (draw.pick(&[0.1, 1e2, 1e4, 1e6]) * tol.eps()).min(0.05);
            let (ka, kl) = draw.pick(&[(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
            trial(
                &mut tally,
                (half, tol),
                |p| {
                    let f = Interval::from_f64;
                    read(f(azimuth) + f(ka) * p, f(long) + f(kl) * p)
                },
                |p| read(azimuth + ka * p, long + kl * p),
                || format!("azimuth {azimuth} long {long} ({ka},{kl}) ±{half:e}"),
            );
        }
        tally.answers_alike("an elbow's window", 100);
    }

    /// **A box whose window is shown at half the run answers over no member
    /// whose window is the run**, and which may refuse. A flare's arc on a wall,
    /// a quarter turn and `past` long: the member's window ends at the quarter
    /// turn, and what is left past it is in band. The box holds the radius at
    /// which the whole run stops being shown, halves, and has the other half of
    /// the arc left. Red where the window's tests are asked as ones that prune.
    #[test]
    fn a_window_shown_over_a_box_is_no_answer_for_a_member_shown_the_run() {
        use geom_core::Interval;
        use geom_core::test_support::members::{Tally, trial};
        let b = band();
        let tol = Tol::witness();
        fn read<T: Decide>(rho: T, past: f64, out: bool) -> Option<bool> {
            let f = T::from_f64;
            let side = if out { T::one() } else { -T::one() };
            let arc = Curve3::circle(
                Point3::new(T::one() + side * rho, T::zero(), T::zero()),
                Vec3::unit_y(),
                geom_core::Size::fixture(rho),
                Vec3::unit_x() * -side,
            );
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(T::one(), Tol::witness()),
            };
            let span = (T::zero(), f(core::f64::consts::FRAC_PI_2) + f(past));
            let b = Band::linear(Tol::witness()).unwrap();
            // Whether anything is left is the answer handed on.
            end_window(&arc, span, SpanEnd::Start, &wall, b)
                .ok()
                .map(|w| w.whole)
        }
        let mut tally = Tally::default();
        for out in [true, false] {
            // Where the run stops being shown: read at a span well past a quarter
            // turn, whose far end says which window was found.
            let halved = |rho: f64| read(rho, 5.0 * b.zero() / rho, out).is_some();
            let mut rho = 0.05;
            while rho < 4.0 {
                let next = rho * 1.05;
                if halved(rho) != halved(next) {
                    let (mut lo, mut hi) = (rho, next);
                    for _ in 0..60 {
                        let mid = f64::midpoint(lo, hi);
                        if halved(mid) == halved(lo) {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    // The middle is on the side that halves.
                    let way = if halved(rho) { -1.0 } else { 1.0 };
                    for half in [0.1, 1.0, 10.0, 1e3] {
                        let half = half * b.zero();
                        // About the turn, and clear of it.
                        let mids = [0.5, 1.5].map(|off| lo + way * half * off);
                        for (mid, past) in mids
                            .into_iter()
                            .flat_map(|m| [2.0, 5.0, 9.0, 30.0].map(|p| (m, p)))
                        {
                            let past = past * b.zero() / lo;
                            trial(
                                &mut tally,
                                (half, tol),
                                |p| read(Interval::from_f64(mid) + p, past, out),
                                |p| read(mid + p, past, out),
                                || format!("out {out} radius {mid} past {past:e} ±{half:e}"),
                            );
                        }
                    }
                }
                rho = next;
            }
        }
        tally.holds("a window over a box", 4);
        assert!(tally.open >= 24, "{tally:?}");
    }
}
