//! The vector-area boundary integral `(1/2)∮(p − ref)×dp` with exact
//! per-carrier closed forms (module docs of [`super`]).

use geom::{Curve3, NurbsCurve3};
use geom_core::interval::Interval;
use geom_core::spline::SpanLocate;
use geom_core::{Lit, Point3, Real, Vec3, lit};

use super::{LoopEdge, PropsError};

/// The loop's vector area `(1/2)∮(p − ref_point)×dp`, traversed in the
/// loop's stored order — for a planar loop this is `n̂ · (signed area)`;
/// for a curved face's boundary it equals `∮_face n dA` by Stokes.
/// Translation-invariant in exact arithmetic (`∮dp = 0`); `ref_point`
/// conditions the floating evaluation (pass the face's anchor).
///
/// A loop whose edges carry their vertices' stored points
/// ([`LoopEdge::vertices`]) is read closed through them: each edge adds
/// its carrier over its span, and each carrier end is joined to its
/// vertex's stored point by a straight segment, levered at that vertex
/// ([`closing_segments`]), so a segment of zero length adds exactly zero
/// at a point scalar; at the interval scalar it adds an enclosure of
/// zero. A loop with no stored points reads its carriers alone.
///
/// Per-edge closed forms (fixed association order, D9):
///
/// - line `a → b`: `(1/2)·(a − ref)×(b − ref)`;
/// - circular arc, `Δ = t1 − t0`: the triangle `ref, p0, p1` plus the
///   segment between the chord and the arc,
///   `(1/2)·[(p0 − ref)×(p1 − p0) + R²·(Δ − sin Δ)·axis]`, negated for
///   reversed traversal;
/// - ellipse arc: the same form with `R² → a·b` — `(P−C)×dP =
///   a·b·dθ·axis` exactly (the eccentric-anomaly parameterization's
///   constant areal rate), so the segment is the circle's under the
///   affine map, `(1/2)·[(p0 − ref)×(p1 − p0) + a·b·(Δ − sin Δ)·axis]`.
///
///   **An arc's lever is its start point, never its centre.** The
///   centre-referenced form `(C − ref)×(p1 − p0) + a·b·Δ·axis` is the
///   same number in ℝ, but its two terms are the sector's size and
///   cancel to the face's, so the chord's rounding reaches the sum
///   times `|C − ref|`. The chord still carries that rounding — `p0`
///   and `p1` are evaluated about `C`, to `ulp(|C|)` — but here it
///   meets only the lever `|p0 − ref|`, the face's own extent: the
///   residual is about `ulp(|C|)·|p0 − ref|` per arc, which for a
///   carrier inside D4's 1 km session box is at the scale of the
///   smallest ε the kernel runs at. That residual is what a closed
///   form's zero pad leaves unbounded.
/// - **non-rational B-spline** (D7 stage-1 promotion made this a
///   reachable at-rest state: a promoted plane keeps its parsed
///   spline boundary carriers): per knot span the integrand
///   `(P − ref)×P′` is a POLYNOMIAL of degree `2k − 1`, and the fixed
///   `k`-point Gauss–Legendre rule integrates that degree **exactly**
///   — a closed form in the same sense as the arc's, not a truncated
///   approximation (fixed nodes, fixed evaluation order, D9; the only
///   error is the scalar's rounding, which `Interval` encloses, the
///   nodes' and weights' with it). Rational carriers keep the typed
///   refusal here — their integrand `B × B′/w²` is rational per span,
///   and no fixed rule integrates it exactly. A plane they bound takes
///   the certified lane instead ([`super::rational_rim`], through
///   topo's quadrature dispatch), which encloses that integral; this
///   arm's refusal is what a door with no quadrature lane (the
///   structural door, a `Dual` read) answers for it.
///
/// # Errors
///
/// [`PropsError::Unimplemented`] on a rational `Nurbs` carrier (the
/// certified lane, [`super::rational_rim`], reads it);
/// [`PropsError::QuadratureUnsupported`] past the Gauss table's
/// degree inventory.
pub fn loop_vector_area<T: SpanLocate>(
    edges: &[LoopEdge<T>],
    ref_point: Point3<T>,
) -> Result<Vec3<T>, PropsError> {
    let half = T::from_f64(0.5);
    let mut acc = Vec3::zero();
    for e in edges {
        let contrib = match e.carrier {
            Curve3::Line(_) => {
                let a = e.p0() - ref_point;
                let b = e.p1() - ref_point;
                a.cross(b) * half
            }
            Curve3::Circle(circle) => {
                let axis = circle.axis();
                let radius = circle.radius();
                arc_vector_area(e, ref_point, axis, radius.powi(2)) * half
            }
            Curve3::Ellipse(ellipse) => {
                let axis = ellipse.axis();
                let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                arc_vector_area(e, ref_point, axis, semi_u * semi_v) * half
            }
            Curve3::Nurbs(ref payload) => nurbs_vector_area(payload, e.t0, e.t1, ref_point)?,
            // The spiric's sector integral `∫ P × P′ dv` carries
            // `√((R + r cos v)² − d²)` against `sin v` and `cos v` — an
            // elliptic integral, no closed form. A face it bounds is
            // measured by the quadrature lane (`super::spiric`).
            // A periodic spline's edge is read on its clamped view, a
            // spline: the loop itself reaches no arm here.
            Curve3::Spiric { .. } | Curve3::Periodic(_) => return Err(PropsError::Unimplemented),
        };
        // Reversed traversal flips the line integral's sign.
        acc = if e.forward {
            acc + contrib
        } else {
            acc - contrib
        };
        acc = acc + closing_segments(e, ref_point) * half;
    }
    Ok(acc)
}

/// **Twice the vector area of the segments that join an edge's carrier
/// to its vertices** (`[geom-brep.face-anchored.closed]`): from the
/// start vertex's stored point to the carrier's traversal start, and
/// from its traversal end to the end vertex's point, each levered at its
/// vertex, so a segment of no length adds an exact zero at a point scalar.
/// The face across
/// the edge reads the same two segments in the opposite sense, and,
/// levered at the same vertex and differenced the other way round, its
/// terms are these negated bit for bit: about one reference point, the
/// two faces' segments cancel exactly. Zero where the loop states no
/// vertex points.
fn closing_segments<T: SpanLocate>(e: &LoopEdge<T>, ref_point: Point3<T>) -> Vec3<T> {
    let Some([v_start, c_start, c_end, v_end]) = e.closure_path() else {
        return Vec3::zero();
    };
    (v_start - ref_point).cross(c_start - v_start) + (v_end - ref_point).cross(v_end - c_end)
}

/// **The vector area of the segments that join an edge's carrier to its
/// vertices** about `ref_point` ([`closing_segments`], halved): what a
/// lane that reads an edge's carrier through a rule of its own (a spiric,
/// a rational spline) adds so the face is read closed through its
/// vertices as every other edge is. Zero where the loop states no vertex
/// points.
pub fn closure_vector_area<T: SpanLocate>(e: &LoopEdge<T>, ref_point: Point3<T>) -> Vec3<T> {
    closing_segments(e, ref_point) * T::from_f64(0.5)
}

/// Twice an arc's vector area about `ref_point`, its areal rate
/// `rate·axis` per unit parameter: the triangle `ref_point, p0, p1` and
/// the segment the arc cuts off its chord (module docs of
/// [`loop_vector_area`]).
fn arc_vector_area<T: SpanLocate>(
    e: &LoopEdge<T>,
    ref_point: Point3<T>,
    axis: Vec3<T>,
    rate: T,
) -> Vec3<T> {
    arc_vector_area_to(e, e.p1(), ref_point, axis, rate)
}

/// [`arc_vector_area`] with the arc's end point given as `p1`: the
/// chord from the arc's start to `p1` and the segment of its stored span.
/// A reader that reads a whole turn's end one turn back, where it is the
/// arc's start, has its chord here ([`super::curved`]'s cylinder).
pub(super) fn arc_vector_area_to<T: SpanLocate>(
    e: &LoopEdge<T>,
    p1: Point3<T>,
    ref_point: Point3<T>,
    axis: Vec3<T>,
    rate: T,
) -> Vec3<T> {
    let p0 = e.p0();
    (p0 - ref_point).cross(p1 - p0) + arc_segment_term(axis, rate, e.t1 - e.t0)
}

/// **The bulge of an arc over its chord**: `Δ − sin Δ` for the signed
/// span `Δ`, read through its one statement, [`Real::less_sin`] (which
/// `profile`'s loop orientation reads for its arcs too). Twice the area
/// between a unit circle's arc and its chord; an arc of the conic
/// `c + a·cos θ + b·sin θ` cuts off `(a × b)·(Δ − sin Δ)` of twice-area,
/// for any signed `Δ` and any `a`, `b`. It reads no centre and no point
/// of the conic, and a short arc's keeps its digits.
pub fn chord_bulge<T: Real>(span: T) -> T {
    span.less_sin()
}

/// **Twice the vector area between a conic arc and its chord**:
/// `axis·rate·(Δ − sin Δ)`, `rate` the arc's areal rate per unit of its
/// parameter (`R²` for a circle, the semi-axes' signed product for an
/// ellipse) and `Δ` its signed span — the one home of the segment term
/// every reading of a conic arc's area adds to its chord's.
pub fn arc_segment_term<T: Real>(axis: Vec3<T>, rate: T, span: T) -> Vec3<T> {
    axis * (rate * chord_bulge(span))
}

/// **A real constant that no `f64` is**, as the `f64` nearest it and the
/// `f64` nearest what that leaves. Entered as their sum it is the first bit
/// for bit at `f64`, and at the interval scalar an enclosure of the
/// constant, where the first alone is a point beside it.
type Split = [Lit; 2];

macro_rules! split {
    ($near:expr, $rest:expr) => {
        [lit!($near), lit!($rest)]
    };
}

/// A [`Split`] constant at the caller's scalar.
fn entered<T: Real>([near, rest]: Split) -> T {
    T::lit(near) + T::lit(rest)
}

/// A fixed quadrature rule on `[−1, 1]`, symmetric about zero: the weight
/// at zero where the rule has a node there, and each positive node, least
/// first, with the weight it shares with its negative.
#[derive(Clone, Copy)]
pub(super) struct Rule {
    centre: Option<Split>,
    pairs: &'static [(Split, Split)],
}

impl Rule {
    /// Each node and its weight, in ascending order of the nodes.
    pub(super) fn nodes<T: Real>(self) -> impl Iterator<Item = (T, T)> {
        let below = self.pairs.iter().rev();
        below
            .map(|&(x, w)| (-entered::<T>(x), entered(w)))
            .chain(self.centre.map(|w| (T::zero(), entered(w))))
            .chain(self.pairs.iter().map(|&(x, w)| (entered(x), entered(w))))
    }
}

/// The rule of eight nodes, exact through degree 15.
pub(super) const OCTET: Rule = match gauss_rule(8) {
    Some(rule) => rule,
    None => unreachable!(),
};

/// The greatest spline degree the exact rules here integrate a face's
/// boundary sums over: the exportable degrees with headroom. Past it the
/// caller refuses typed rather than truncating.
// work-bound: unspendable — no loop: a degree, past which there is no rule and the face is refused
const SPLINE_DEGREE_MAX: usize = 5;

/// The fixed Gauss–Legendre rules on `[−1, 1]`, by node count `n`
/// (exact through polynomial degree `2n − 1`), at the counts the vector
/// area (`n = k`) and a planar face's strip (`2n ≥ 3k`,
/// [`planar_spline_rule`]) take through degree [`SPLINE_DEGREE_MAX`].
///
/// Each constant is split from its 70-digit value
/// (`scripts/oracles/gauss_rule_mpmath.py`).
const fn gauss_rule(n: usize) -> Option<Rule> {
    Some(match n {
        1 => Rule {
            centre: Some(split!(2.0, 0.0)),
            pairs: const { &[] },
        },
        2 => Rule {
            centre: None,
            pairs: const {
                &[(
                    split!(0.577_350_269_189_625_7, 3.345_028_073_935_634_5e-17),
                    split!(1.0, 0.0),
                )]
            },
        },
        3 => Rule {
            centre: Some(split!(0.888_888_888_888_888_8, 4.934_324_553_889_584_4e-17)),
            pairs: const {
                &[(
                    split!(0.774_596_669_241_483_4, -2.724_206_173_492_736_3e-17),
                    split!(0.555_555_555_555_555_6, -2.467_162_276_944_792_2e-17),
                )]
            },
        },
        4 => Rule {
            centre: None,
            pairs: const {
                &[
                    (
                        split!(0.339_981_043_584_856_26, 7.491_321_706_962_178e-18),
                        split!(0.652_145_154_862_546_1, 4.785_081_484_250_838_7e-17),
                    ),
                    (
                        split!(0.861_136_311_594_052_6, 2.686_141_298_670_239e-18),
                        split!(0.347_854_845_137_453_85, 7.660_336_388_749_442e-18),
                    ),
                ]
            },
        },
        5 => Rule {
            centre: Some(split!(0.568_888_888_888_888_9, 4.934_324_553_889_585e-19)),
            pairs: const {
                &[
                    (
                        split!(0.538_469_310_105_683_1, -1.667_815_489_469_664_6e-17),
                        split!(0.478_628_670_499_366_47, -2.861_621_791_582_120_2e-18),
                    ),
                    (
                        split!(0.906_179_845_938_664, 2.909_730_553_174_891e-17),
                        split!(0.236_926_885_056_189_08, 2.614_905_563_887_641_3e-18),
                    ),
                ]
            },
        },
        6 => Rule {
            centre: None,
            pairs: const {
                &[
                    (
                        split!(0.238_619_186_083_196_9, 3.917_524_250_872_457e-18),
                        split!(0.467_913_934_572_691_04, 1.032_833_888_349_481_7e-17),
                    ),
                    (
                        split!(0.661_209_386_466_264_5, 3.212_031_102_377_179e-17),
                        split!(0.360_761_573_048_138_6, 1.302_035_091_060_156_5e-18),
                    ),
                    (
                        split!(0.932_469_514_203_152, -2.224_576_391_529_02e-17),
                        split!(0.171_324_492_379_170_36, -1.163_037_397_455_497_4e-17),
                    ),
                ]
            },
        },
        8 => Rule {
            centre: None,
            pairs: const {
                &[
                    (
                        split!(0.183_434_642_495_649_8, -2.896_768_206_985_904_6e-18),
                        split!(0.362_683_783_378_362, -7.247_673_235_210_18e-18),
                    ),
                    (
                        split!(0.525_532_409_916_329, -4.999_907_577_775_897e-18),
                        split!(0.313_706_645_877_887_27, 1.826_860_043_779_111e-17),
                    ),
                    (
                        split!(0.796_666_477_413_626_7, 1.162_571_982_974_972_4e-17),
                        split!(0.222_381_034_453_374_48, -1.150_730_142_922_728_3e-17),
                    ),
                    (
                        split!(0.960_289_856_497_536_3, -5.548_850_679_084_28e-17),
                        split!(0.101_228_536_290_376_26, 4.863_742_266_463_526e-19),
                    ),
                ]
            },
        },
        _ => return None,
    })
}

/// **Twice a planar loop's signed area and its first moment about
/// `at`**, along the unit `normal`: `∮ (q × dq)·n̂` and `∫ q dA`, `q` a
/// point less `at`. Summed over a face's loops, their quotient (the area
/// halved) is the face's area centroid less `at`.
///
/// Each edge adds the triangles that its stretches make with `at`, a
/// triangle's moment its area at a third of its two far corners:
///
/// - a line, and a conic arc's chord, one triangle;
/// - a conic arc, its segment over the chord too: twice-area
///   `a·b·(Δ − sin Δ)` ([`chord_bulge`]) and moment `(2/3)·a·b·sin³(Δ/2)`
///   along the arm from its centre to the arc's middle point, for a circle
///   and its affine image alike and for any signed span `Δ`. It is taken
///   off the middle point, where a flat arc's far centre cancels;
/// - a spline, clamped or a loop: the sum over [`OCTET`]'s nodes on each
///   knot span. It is the moment to rounding on a non-rational one through
///   degree 5 (the integrand's degree is `3k − 1`). On a rational one it is
///   a sum, and a far one where the weights are uneven: a quarter turn's
///   middle weight of 10 puts the centroid off by a hundredth of the
///   face's width, and one of 100 by a fifth;
/// - a spiric: that sum on each of [`PIECES`] equal stretches.
///
/// A loop's edge whose ends are no single points has no spans to read
/// ([`geom::PeriodicNurbs3::clamped_view`]), and its moment is poison.
///
/// The gaps between an edge's carrier and its vertices, which the vector
/// area closes ([`loop_vector_area`]), are left out: they move the
/// centroid by about the gap, and it is read where a place within the
/// face serves.
pub fn planar_moment<T: SpanLocate>(
    edges: &[LoopEdge<T>],
    at: Point3<T>,
    normal: Vec3<T>,
) -> (T, Vec3<T>) {
    let third = T::share(geom_core::Share::of(1_u32, 3_u32));
    let fan = |q: Vec3<T>, d: Vec3<T>| q.cross(d).dot(normal);
    edges
        .iter()
        .fold((T::zero(), Vec3::zero()), |(area, moment), e| {
            let (a, m) = match (&e.carrier, e.carrier.conic()) {
                (_, Some(conic)) => {
                    let (from, to) = (e.p0() - at, e.p1() - at);
                    let chord = fan(from, to - from);
                    let span = e.t1 - e.t0;
                    let half = T::from_f64(0.5);
                    let (a, b) = conic.semi_axes();
                    let rate = a * b * conic.axis().dot(normal);
                    let bulge = rate * chord_bulge(span);
                    let middle = (e.t0 + e.t1) * half;
                    let arm = -conic.second_derivative_at(middle);
                    let sine = (span * half).sin();
                    (
                        chord + bulge,
                        (from + to) * (chord * half * third)
                            + (conic.point_at(middle) - at) * (bulge * half)
                            + arm * (rate * sine.powi(3) * T::from_f64(2.0) * third - bulge * half),
                    )
                }
                (Curve3::Line(_), None) => {
                    let (from, to) = (e.p0() - at, e.p1() - at);
                    let chord = fan(from, to - from);
                    (chord, (from + to) * (chord * T::from_f64(0.5) * third))
                }
                (carrier, None) => {
                    let step = |(a, m): (T, Vec3<T>), p: Point3<T>, d: Vec3<T>, w: T| {
                        let q = p - at;
                        let swept = fan(q, d) * w;
                        (a + swept, m + q * (swept * third))
                    };
                    let zero = (T::zero(), Vec3::zero());
                    let poisoned = |p: T| (p, Vec3::zero().map(|_: T| p));
                    match carrier.clamped_net((e.t0, e.t1)) {
                        Some(Ok(net)) => nurbs_gauss((&net, e.t0, e.t1), OCTET, zero, step)
                            .unwrap_or_else(poisoned),
                        Some(Err(_)) => poisoned(geom_core::poison()),
                        None => pieces_gauss((carrier, e.t0, e.t1), zero, step),
                    }
                }
            };
            if e.forward {
                (area + a, moment + m)
            } else {
                (area - a, moment - m)
            }
        })
}

/// The equal stretches [`planar_moment`] sums a carrier with no knot spans
/// over.
// work-bound: construction — the sum over them is the centroid that is read, and a finer one is another number
const PIECES: u32 = 16;

/// [`nurbs_gauss`] over [`PIECES`] equal stretches of `[t0, t1]`, by
/// [`OCTET`].
fn pieces_gauss<T: SpanLocate, S>(
    (curve, t0, t1): (&Curve3<T>, T, T),
    start: S,
    mut step: impl FnMut(S, Point3<T>, Vec3<T>, T) -> S,
) -> S {
    let half = T::from_f64(0.5);
    (0..PIECES).fold(start, |acc, i| {
        let end = |i: u32| T::station(t0, t1, i, PIECES);
        let (lo, hi) = (end(i), end(i + 1));
        let (mid, half) = ((lo + hi) * half, (hi - lo) * half);
        OCTET.nodes::<T>().fold(acc, |acc, (x, w)| {
            let (p, d) = curve.ders1(mid + half * x);
            step(acc, p, d, half * w)
        })
    })
}

/// **Whether [`loop_vector_area`] reads this carrier**, exactly as it
/// does: a line, a circle, an ellipse, and a non-rational B-spline whose
/// degree the fixed Gauss inventory covers. It refuses a spiric, a
/// rational spline and a non-rational spline past that inventory (degree
/// over 5). The one spelling of that set, which `topo`'s quadrature
/// regions join across.
#[must_use]
pub fn vector_area_reads<T: SpanLocate>(carrier: &Curve3<T>) -> bool {
    match carrier {
        Curve3::Line(_) | Curve3::Circle(..) | Curve3::Ellipse(..) => true,
        Curve3::Nurbs(c) => spline_gauss_rule(c).is_some(),
        Curve3::Spiric { .. } | Curve3::Periodic(_) => false,
    }
}

/// **One edge's term of [`loop_vector_area`] about `ref_point`, its curve
/// levered at its own start**: its vector area about its start vertex, and
/// the triangle from `ref_point` to that vertex and the edge's end. The two
/// sum to the edge's term about `ref_point`, and only the triangle, over
/// two stored points, meets the lever from it. An edge far from the point
/// its loop is read about then keeps its own width: read directly, each of a
/// spline's Gauss nodes is levered, and its width with it. A spline's own
/// term is its exact form over its Bernstein rows
/// ([`super::rational_rim::spline_vector_area`]), as wide as its control
/// points round, where that form has an answer. An edge with no stated
/// vertices is levered at its carrier's start.
///
/// # Errors
///
/// As [`loop_vector_area`].
pub fn edge_vector_area(
    e: &LoopEdge<Interval>,
    ref_point: Point3<Interval>,
) -> Result<Vec3<Interval>, PropsError> {
    let (start, end) = e.vertex_points().unwrap_or_else(|| e.traversal_ends());
    let spline = match &e.carrier {
        Curve3::Nurbs(c) => super::rational_rim::spline_vector_area(c, (e.t0, e.t1), start),
        _ => None,
    };
    let own = match spline {
        Some(area) => {
            let along = if e.forward { area } else { -area };
            along + closure_vector_area(e, start)
        }
        None => loop_vector_area(core::slice::from_ref(e), start)?,
    };
    Ok(own + (start - ref_point).cross(end - start) * Interval::from_f64(0.5))
}

/// **The plane a carrier that [`loop_vector_area`] refuses states it lies
/// in**: a point of it, and its normal.
#[derive(Debug, Clone, Copy)]
pub struct StatedPlane<T: Real> {
    /// A point of the plane.
    pub point: Point3<T>,
    /// Its normal, unit but for the rounding of the frame it is read from.
    pub normal: Vec3<T>,
}

/// The plane `carrier` states it lies in, where its vector area does not
/// read ([`vector_area_reads`]): a spiric's cutting plane. `None` for a
/// spline, whose plane, if it has one, nothing states, and for every
/// carrier that reads.
///
/// The spiric's normal is `(axis × u_ref) × axis`, and not `u_ref`: the
/// curve is `centre + u_ref·offset` plus a combination of `axis` and
/// `axis × u_ref`, so this is the plane it lies in exactly, whatever the
/// frame's own rounding.
#[must_use]
pub fn stated_plane<T: Real>(carrier: &Curve3<T>) -> Option<StatedPlane<T>> {
    match carrier {
        Curve3::Spiric { frame, offset, .. } => {
            let axis = frame.axis();
            Some(StatedPlane {
                point: frame.origin() + frame.u_ref() * *offset,
                normal: axis.cross(frame.u_ref()).cross(axis),
            })
        }
        Curve3::Line(_)
        | Curve3::Circle(..)
        | Curve3::Ellipse(..)
        | Curve3::Nurbs(_)
        | Curve3::Periodic(_) => None,
    }
}

/// **A plane edge's vector area, short of one scalar**: the edge's term
/// about a point `ref` is `chord + β·normal`, `β` in `bulge` and the same
/// for every `ref`; the edge traversed the other way has `−chord` and
/// `−β` ([`planar_edge_area`]).
#[derive(Debug, Clone, Copy)]
pub struct PlanarEdgeArea {
    /// The triangle `ref, p0, p1` and the segments that join the carrier
    /// to its vertices ([`closing_segments`]), as the edge is traversed.
    pub chord: Vec3<Interval>,
    /// The edge's plane's normal ([`stated_plane`]).
    pub normal: Vec3<Interval>,
    /// What `β`, the area between the edge and its chord, lies in.
    pub bulge: Interval,
}

/// The edge's vector area about `ref_point` in the parts
/// [`PlanarEdgeArea`] names, for an edge whose carrier states its plane
/// ([`stated_plane`]); `None` for any other.
///
/// About its own start point `p0` the curve's vector area is
/// `½∫(p − p0)×dp`, both factors in the plane, so it lies along the
/// normal; and `|p − p0|` is at most the edge's length `L`, so
/// `|β| ≤ ½L²`. That is no estimate of the area: it serves a reader that
/// multiplies `β` by a lever along the normal which is nothing but
/// rounding, and no quadrature is spent on it.
#[must_use]
pub fn planar_edge_area(
    e: &LoopEdge<Interval>,
    ref_point: Point3<Interval>,
) -> Option<PlanarEdgeArea> {
    let plane = stated_plane(&e.carrier)?;
    let half = Interval::from_f64(0.5);
    let (p0, p1) = (e.p0(), e.p1());
    let triangle = (p0 - ref_point).cross(p1 - p0);
    let triangle = if e.forward { triangle } else { -triangle };
    let most = length_bound(&e.carrier, (e.t0, e.t1)).powi(2) * half;
    Some(PlanarEdgeArea {
        chord: (triangle + closing_segments(e, ref_point)) * half,
        normal: plane.normal,
        bulge: most * Interval::from_bounds(-1.0, 1.0),
    })
}

/// The fixed rule that integrates a spline carrier's vector area exactly
/// ([`nurbs_vector_area`]): `None` for a rational carrier, and for a
/// degree past the inventory.
fn spline_gauss_rule<T: SpanLocate>(curve: &NurbsCurve3<T>) -> Option<Rule> {
    if is_rational(curve) || curve.degree() > SPLINE_DEGREE_MAX {
        return None;
    }
    gauss_rule(curve.degree().max(1))
}

/// The refusal of a non-rational spline past [`SPLINE_DEGREE_MAX`].
fn past_the_rules() -> PropsError {
    PropsError::QuadratureUnsupported {
        what: "a non-rational B-spline boundary carrier of degree > 5 — the exact \
               Gauss inventory covers the exportable degrees; extend the table \
               before integrating higher",
    }
}

/// The fixed rule that integrates a planar face's strip over a spline
/// carrier exactly: its integrand has degree `3k − 1` on each knot span
/// (`super::planar`).
///
/// # Errors
///
/// As [`loop_vector_area`]: a rational carrier, and a degree past the
/// inventory.
pub(super) fn planar_spline_rule<T: SpanLocate>(
    curve: &NurbsCurve3<T>,
) -> Result<Rule, PropsError> {
    if is_rational(curve) {
        return Err(PropsError::Unimplemented);
    }
    let k = curve.degree().max(1);
    (k <= SPLINE_DEGREE_MAX)
        .then(|| gauss_rule((3 * k).div_ceil(2)))
        .flatten()
        .ok_or_else(past_the_rules)
}

/// Is this carrier rational: are its weights not all one plain constant
/// ([`NurbsCurve3::constant_weight`])? The one spelling of the question
/// the closed form refuses on ([`nurbs_vector_area`]) and the certified
/// lane answers ([`super::rational_rim`]).
#[must_use]
pub fn is_rational<T: SpanLocate>(curve: &NurbsCurve3<T>) -> bool {
    curve.constant_weight().is_none()
}

/// `(1/2)∫_{t0}^{t1} (P(t) − ref)×P′(t) dt` for a **non-rational**
/// B-spline carrier ([`NurbsCurve3::constant_weight`]), exact (module
/// docs of [`loop_vector_area`]: the per-span polynomial integrand meets the fixed `k`-point Gauss rule
/// that integrates its degree exactly). A rational carrier refuses
/// [`PropsError::Unimplemented`]; [`super::rational_rim`] encloses it.
///
/// The spans are walked by [`nurbs_gauss`].
fn nurbs_vector_area<T: SpanLocate>(
    curve: &NurbsCurve3<T>,
    t0: T,
    t1: T,
    ref_point: Point3<T>,
) -> Result<Vec3<T>, PropsError> {
    if is_rational(curve) {
        return Err(PropsError::Unimplemented);
    }
    let rule = spline_gauss_rule(curve).ok_or_else(past_the_rules)?;
    let twice = nurbs_gauss((curve, t0, t1), rule, Vec3::zero(), |acc, p, d, w| {
        acc + (p - ref_point).cross(d) * w
    });
    Ok(match twice {
        Ok(twice) => twice * T::from_f64(0.5),
        Err(poison) => Vec3::<T>::zero().map(|_| poison),
    })
}

/// **A sum over `rule`'s nodes on each knot span the interval `[t0, t1]`
/// reaches**: `step(sum, P, P′, w)`, `w` the node's weight times its
/// sub-interval's half-length. `Err` holds the poison of an end that
/// locates no span, in every channel the ends carry.
///
/// Span walking is generic-scalar sound: the covered span range comes
/// from [`SpanLocate::locate_spans`] at the interval's ends, each
/// span's sub-interval is clipped with the scalar's own total
/// `min`/`max` (Q1: no raw comparisons), and a span the interval does
/// not reach clips to length ≤ 0, whose `max(0)` half-length zeroes
/// its contribution identically — no value branching anywhere.
pub(super) fn nurbs_gauss<T: SpanLocate, S>(
    (curve, t0, t1): (&NurbsCurve3<T>, T, T),
    rule: Rule,
    start: S,
    mut step: impl FnMut(S, Point3<T>, Vec3<T>, T) -> S,
) -> Result<S, T> {
    let kv = curve.knots_f64_interim();
    let (Some(lo_spans), Some(hi_spans)) = (t0.locate_spans(kv), t1.locate_spans(kv)) else {
        return Err(geom_core::spline::poison_from(t0 + t1));
    };
    let first = lo_spans.first.index().min(hi_spans.first.index());
    let last = lo_spans.last.index().max(hi_spans.last.index());
    let half = T::from_f64(0.5);
    let mut acc = start;
    for index in first..=last {
        // Emptiness check and span validation are one step.
        let Some(span) = curve.span(index) else {
            continue;
        };
        let held = curve.knot_values().values();
        let lo = t0.max(held[index]);
        let hi = t1.min(held[index + 1]);
        let half_len = ((hi - lo) * half).max(T::zero());
        let mid = (lo + hi) * half;
        for (x, w) in rule.nodes::<T>() {
            let t = mid + half_len * x;
            // The point and its derivative at one parameter: one
            // order-1 basis pass answers both.
            let (p, d) = span.ders1_in_span(t);
            acc = step(acc, p, d, half_len * w);
        }
    }
    Ok(acc)
}

/// A curved edge's term in a planar loop's winding sum.
#[derive(Debug, Clone, Copy)]
pub struct SegmentTerm<S: Real> {
    /// Twice the vector area between the edge as traversed and its
    /// chord: the vector area about the edge's own start point, which no
    /// chord through that point changes.
    pub bulge: Vec3<S>,
    /// An upper bound on the edge's length.
    pub length: S,
}

/// **How a planar winding sum reads an edge of each carrier** — the one
/// table of it ([`segment_kind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentKind {
    /// A line: the edge is its chord and has no bulge.
    Chord,
    /// A closed form at the caller's scalar ([`closed_segment_term`]): a
    /// circle, an ellipse, and a spline [`loop_vector_area`] integrates
    /// exactly ([`vector_area_reads`]).
    Closed,
    /// A certified enclosure alone ([`SegmentQ`]): a spiric, a rational
    /// spline, and a non-rational one past the exact rule's degrees.
    Enclosed,
}

/// The reading a planar winding sum takes of `carrier`.
#[must_use]
pub fn segment_kind<T: SpanLocate>(carrier: &Curve3<T>) -> SegmentKind {
    match carrier {
        Curve3::Line(_) => SegmentKind::Chord,
        Curve3::Circle(..) | Curve3::Ellipse(..) => SegmentKind::Closed,
        Curve3::Nurbs(c) if spline_gauss_rule(c).is_some() => SegmentKind::Closed,
        Curve3::Nurbs(_) | Curve3::Spiric { .. } | Curve3::Periodic(_) => SegmentKind::Enclosed,
    }
}

/// **The closed-form term of one traversed edge**, `(t0, t1)` the carrier
/// interval it spans and `forward` whether the traversal runs with the
/// carrier's parameter. `None` for a carrier that is not
/// [`SegmentKind::Closed`].
///
/// - A conic: `(axis · a·b · (Δ − sin Δ), |Δ|·max(a, b))`
///   ([`arc_segment_term`]), odd in the signed span `Δ`; the length is
///   exact for a circle and an upper bound for an ellipse.
/// - A non-rational spline: `∫ (P − P(t0)) × P′ dt` over the interval,
///   exact per knot span ([`loop_vector_area`]'s rule), negated for a
///   reversed traversal.
///
/// The length is summed over the edge's own stretch
/// ([`geom::carrier_speed::length_hi`]): a circle's is exact, an
/// ellipse's and a spline's are upper bounds that are not charged for a
/// faster stretch elsewhere on the carrier.
///
/// At `Interval` every arm encloses its integral: the spline's rule enters
/// its nodes and weights as enclosures too. That enclosure widens as
/// the spans shorten
/// ([`super::rational_rim::spline_vector_area`]), where [`SegmentQ`]'s
/// keeps to the control points' rounding.
pub fn closed_segment_term<T: SpanLocate>(
    (carrier, (t0, t1)): (&Curve3<T>, (T, T)),
    forward: bool,
) -> Option<SegmentTerm<T>> {
    let bulge = match carrier.conic() {
        Some(conic) => {
            let (a, b) = conic.semi_axes();
            let span = if forward { t1 - t0 } else { t0 - t1 };
            arc_segment_term(conic.axis(), a * b, span)
        }
        None => spline_bulge(carrier, (t0, t1), forward)?,
    };
    Some(SegmentTerm {
        bulge,
        length: length_bound(carrier, (t0, t1)),
    })
}

/// An upper bound on the length of `carrier` over `(t0, t1)`, summed
/// over the edge's own stretch ([`geom::carrier_speed::length_hi`]).
fn length_bound<T: SpanLocate>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> T {
    geom::carrier_speed::length_hi(carrier, t0, t1)
}

/// A spline arc's bulge where [`nurbs_vector_area`] reads it; `None` for
/// any other carrier, and for a spline it refuses.
fn spline_bulge<T: SpanLocate>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    forward: bool,
) -> Option<Vec3<T>> {
    let Curve3::Nurbs(curve) = carrier else {
        return None;
    };
    let half = nurbs_vector_area(curve, t0, t1, curve.eval(t0)).ok()?;
    let bulge = half + half;
    Some(if forward { bulge } else { -bulge })
}

/// A [`SegmentQ`] has no term at a piece count: a piece whose enclosure
/// does not certify there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoTermAt;

/// **One traversed edge as the certified winding sum reads it**, at the
/// interval scalar: built once per edge ([`SegmentQ::of`]) and read at
/// each piece count a refinement asks for ([`SegmentQ::term`]).
#[derive(Debug, Clone)]
pub enum SegmentQ {
    /// A line (`None`, its chord) or a conic's closed form, which no
    /// piece count moves.
    Closed(Option<SegmentTerm<Interval>>),
    /// A spiric arc: [`super::spiric`]'s enclosure of its vector area
    /// about its start point, and its piecewise length bound.
    Spiric(Box<super::spiric::SpiricEdgeQ>),
    /// A spline arc, rational or not: [`super::rational_rim`]'s
    /// enclosure of its vector area about its start point, and the
    /// certified bound on its length over its own stretch.
    Spline(super::rational_rim::RationalEdgeQ, Interval),
}

impl SegmentQ {
    /// The edge on `carrier` over `(t0, t1)`, traversed `forward` or
    /// against the parameter, a periodic spline's on its clamped view over
    /// the span. `None` for a spline whose enclosure does not build: its
    /// interval's ends or its knots are not exact parameters, its view or
    /// decomposition refuses, or its length bound is not certified.
    #[must_use]
    pub fn of(
        (carrier, (t0, t1)): (&Curve3<Interval>, (Interval, Interval)),
        forward: bool,
    ) -> Option<Self> {
        let length = || length_bound(carrier, (t0, t1));
        // Not [`segment_kind`]'s split: every spline is read off its
        // Bernstein rows here, one with a closed form too, whose Gauss
        // enclosure widens as its spans shorten ([`closed_segment_term`]).
        Some(match carrier {
            Curve3::Line(_) | Curve3::Circle(..) | Curve3::Ellipse(..) => {
                Self::Closed(closed_segment_term((carrier, (t0, t1)), forward))
            }
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let rv = |v: Vec3<Interval>| [v.x, v.y, v.z];
                Self::Spiric(Box::new(super::spiric::SpiricEdgeQ {
                    centre: rv(center - carrier.eval(t0)),
                    axis: rv(axis),
                    normal: rv(u_ref),
                    major: major_radius,
                    minor: minor_radius,
                    offset: *offset,
                    t0,
                    t1,
                    forward,
                }))
            }
            Curve3::Nurbs(curve) => {
                let length = length();
                if !length.is_certified() {
                    return None;
                }
                let edge =
                    super::rational_rim::rational_edge_q(curve, t0, t1, forward, curve.eval(t0))
                        .ok()?;
                Self::Spline(edge, length)
            }
            // A periodic spline's span is read on its clamped view, a
            // spline in the carrier's own parameter.
            Curve3::Periodic(loop_) => {
                let exact = super::bracket::exact_point;
                let (a, b) = (exact(t0)?, exact(t1)?);
                let span = if a <= b { (t0, t1) } else { (t1, t0) };
                let view = loop_.clamped_view(span).ok()?;
                return Self::of(
                    (&Curve3::Nurbs(std::sync::Arc::new(view)), (t0, t1)),
                    forward,
                );
            }
        })
    }

    /// The edge's term at `pieces` (per Bézier span on a spline):
    /// `Ok(None)` for a line.
    ///
    /// # Errors
    ///
    /// [`NoTermAt`] for a spiric with a piece whose `f` is not certified
    /// positive at `pieces`.
    pub fn term(&self, pieces: usize) -> Result<Option<SegmentTerm<Interval>>, NoTermAt> {
        let twice = |[x, y, z]: super::quad::RVec3| {
            let half = Vec3::new(x, y, z);
            half + half
        };
        match self {
            Self::Closed(term) => Ok(*term),
            Self::Spiric(edge) => {
                let length = super::spiric::spiric_length_bound(edge, pieces).ok_or(NoTermAt)?;
                Ok(Some(SegmentTerm {
                    bulge: twice(super::spiric::spiric_vector_area(edge, pieces)),
                    length: Interval::from_certified(length),
                }))
            }
            Self::Spline(edge, length) => Ok(Some(SegmentTerm {
                bulge: twice(super::rational_rim::rational_vector_area_split(edge, pieces).0),
                length: *length,
            })),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **Each rule's constants are enclosed at `Interval`, and are the
    /// correctly rounded ones at `f64`**: every one holds the real number its
    /// split states, which a point at the nearest `f64` does not where
    /// anything is left; and the rule's moments `Σ w·xʲ` hold `2/(j + 1)`
    /// for every even `j` it integrates.
    #[test]
    fn a_gauss_rules_constants_are_enclosed() {
        use geom_core::interval::certification::Certification as _;
        use geom_core::test_support::RawEnds as _;
        // An end less the nearest `f64` is exact.
        let holds = |got: Interval, [near, rest]: Split| {
            got.lo() - near.get() <= rest.get() && rest.get() <= got.hi() - near.get()
        };
        for n in (1..9).filter(|&n| n != 7) {
            let rule = gauss_rule(n).unwrap();
            let split = rule
                .pairs
                .iter()
                .flat_map(|&(x, w)| [x, w])
                .chain(rule.centre);
            for c in split {
                let [near, rest] = c.map(Lit::get);
                assert_eq!(entered::<f64>(c).to_bits(), near.to_bits());
                assert!(holds(entered(c), c), "{n} nodes: {c:?}");
                assert_eq!(holds(Interval::point(near), c), rest == 0.0);
            }
            let nodes: Vec<(Interval, Interval)> = rule.nodes().collect();
            assert_eq!(nodes.len(), n);
            assert!(
                nodes
                    .windows(2)
                    .all(|w| matches!(w, [a, b] if a.0.hi() < b.0.lo()))
            );
            for j in (0..2 * n).step_by(2) {
                let sum = nodes.iter().fold(Interval::point(0.0), |sum, &(x, w)| {
                    sum + (0..j).fold(w, |p, _| p * x)
                });
                #[allow(clippy::cast_precision_loss)]
                let scaled = sum * Interval::point((j + 1) as f64);
                assert!(
                    scaled.contains(2.0) && scaled.width() < 1e-13,
                    "{n} nodes, moment {j}: {scaled:?}"
                );
            }
        }
    }

    /// **A planar loop's area and moment are those of its points**, on each
    /// carrier, closed by its chord, in a leaning plane away from the
    /// origin: against a fan over forty thousand chords of it, a route that
    /// reads the carrier's points alone. Cutting the edge in two moves
    /// neither, and the loop run backwards negates both.
    #[test]
    fn a_planar_moment_is_its_points_own() {
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Size, Tol};
        let normal = Vec3::new(0.48, 0.64, 0.6);
        let (u, v) = normal.orthonormal_basis();
        let centre = Point3::new(3.0, -2.0, 5.0);
        let on = |x: f64, y: f64| centre + u * x + v * y;
        let spline = |knots: Vec<f64>, k: usize, net: Vec<Point3<f64>>, w: Vec<f64>| {
            let knots = geom_core::spline::Knots::from(KnotVector::clamped(knots, k).unwrap());
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(knots.fixture_at(|x| x), net, w).unwrap(),
            ))
        };
        let circle = |axis| Curve3::circle(centre, axis, Size::fixture(0.7), u);
        let ellipse = Curve3::ellipse(
            centre,
            normal,
            Size::fixture(0.9),
            Size::fixture(0.4),
            u + v,
        );
        // A cubic loop of twelve lobes, deeper on one side of it.
        let lobes = (0_u32..48).map(|i| {
            let t = core::f64::consts::TAU * f64::from(i) / 48.0;
            let r = 1.0 + 0.2 * (if i % 4 < 2 { 1.0 } else { -1.0 }) * (1.5 + t.cos());
            on(r * t.cos(), r * t.sin())
        });
        let knots = (0_u32..48).map(f64::from).collect();
        let lobed = geom::PeriodicNurbs3::new(3, knots, lobes.collect(), 48.0).unwrap();
        let lobed = Curve3::Periodic(std::sync::Arc::new(lobed));
        let ring = geom::RingTorus::fixture(1.0, 0.4, Tol::witness());
        let band = Band::linear(Tol::witness()).unwrap();
        let spiric = Curve3::spiric(centre - normal * 0.3, v, normal, ring, 0.3, band);
        let carriers = [
            ("arc", circle(normal), (0.3, 1.2)),
            ("long arc", circle(normal), (0.3, 5.9)),
            ("arc of the other turn", circle(-normal), (-2.0, 1.0)),
            (
                "whole circle",
                circle(normal),
                (0.0, core::f64::consts::TAU),
            ),
            ("ellipse", ellipse.unwrap(), (-0.4, 2.6)),
            (
                "cubic",
                spline(
                    vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0],
                    3,
                    vec![
                        on(0.0, 0.0),
                        on(1.0, 0.1),
                        on(0.9, 1.0),
                        on(0.2, 0.8),
                        on(0.0, 0.5),
                    ],
                    vec![1.0; 5],
                ),
                (0.0, 1.0),
            ),
            (
                "rational quarter",
                spline(
                    vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                    2,
                    vec![on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0)],
                    vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
                ),
                (0.0, 1.0),
            ),
            ("lobed loop", lobed.clone(), (0.0, 48.0)),
            ("lobed loop across its seam", lobed, (30.4, 61.3)),
            ("spiric", spiric.unwrap(), (0.2, 3.0)),
        ];
        let at = on(-0.2, 0.3);
        for (what, carrier, (t0, t1)) in carriers {
            const N: u32 = 40_000;
            let station = |i: u32| carrier.eval(t0 + (t1 - t0) * f64::from(i) / f64::from(N));
            // The carrier's own plane: a fixture off it would be no loop of it.
            assert!(
                (0..=N).all(|i| (station(i) - at).dot(normal).abs() < 1e-12),
                "{what}"
            );
            let triangle = |a: Point3<f64>, b: Point3<f64>| {
                let twice = (a - at).cross(b - at).dot(normal);
                (twice, ((a - at) + (b - at)) * (twice / 6.0))
            };
            let want = (0..N)
                .map(|i| triangle(station(i), station(i + 1)))
                .chain([triangle(station(N), station(0))])
                .fold((0.0, Vec3::zero()), |(a, m), (b, n)| (a + b, m + n));
            let (chord, length) = geom::Line::chord(carrier.eval(t1), carrier.eval(t0));
            let piece = |t0: f64, t1: f64, forward| {
                LoopEdge::hand_built(carrier.clone(), t0, t1, forward, 0, 1)
            };
            let back = |forward| {
                let line = Curve3::line(chord.origin, chord.dir);
                LoopEdge::hand_built(line, 0.0, length, forward, 1, 0)
            };
            // A whole circle's chord has no direction, and adds nothing.
            let closed = |mut edges: Vec<LoopEdge<f64>>, forward| {
                if length > 1e-9 {
                    edges.push(back(forward));
                }
                planar_moment(&edges, at, normal)
            };
            let cut = t0 + 0.37 * (t1 - t0);
            let whole = closed(vec![piece(t0, t1, true)], true);
            let cut = closed(vec![piece(t0, cut, true), piece(cut, t1, true)], true);
            let back = closed(vec![piece(t0, t1, false)], false);
            for (how, (area, moment)) in
                [("whole", whole), ("cut", cut), ("back", (-back.0, -back.1))]
            {
                assert!(
                    (area - want.0).abs() < 1e-6 && (moment - want.1).norm() < 1e-6,
                    "{what}, {how}: {area}, {moment:?} against {want:?}"
                );
            }
        }
    }

    /// A poison end locates no span, so the NURBS area is poison in every
    /// channel the ends carry — at `Dual` the derivative channel too,
    /// where a bare `from_f64(NaN)` would be a dual constant whose
    /// derivative reads as a zero.
    #[test]
    fn a_poison_end_integrates_to_poison_in_every_dual_channel() {
        use geom_core::Dual64;
        use geom_core::spline::KnotVector;
        let c = |x: f64, y: f64| {
            Point3::new(
                Dual64::constant(x),
                Dual64::constant(y),
                Dual64::constant(0.0),
            )
        };
        let curve = NurbsCurve3::new(
            geom_core::spline::Knots::from(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            )
            .fixture_at(geom_core::Real::from_f64),
            vec![c(0.0, 0.0), c(1.0, 2.0), c(2.0, 0.0), c(3.0, 1.0)],
            vec![geom_core::Real::one(); 4],
        )
        .unwrap();
        let a = nurbs_vector_area(
            &curve,
            Dual64::variable(f64::NAN),
            Dual64::constant(1.0),
            c(0.0, 0.0),
        )
        .unwrap();
        for v in [a.x, a.y, a.z] {
            assert!(v.value.is_nan() && v.deriv.is_nan(), "{a:?}");
        }
    }

    /// **A spiric edge's area is its chord's triangle and a multiple of
    /// its plane's normal**: about two points, one off the plane, and
    /// traversed either way, what [`planar_edge_area`] leaves of the
    /// edge's enclosed vector area ([`super::super::spiric`]) is one `β`
    /// along the normal, inside the bulge it states.
    #[test]
    fn a_spiric_edges_area_is_its_chords_and_a_bulge_along_its_normal() {
        use super::super::spiric::{SpiricEdgeQ, spiric_vector_area};
        use geom_core::interval::{certified_hi, certified_lo};
        let iv = Interval::from_f64;
        let point = |x: f64, y: f64, z: f64| Point3::new(iv(x), iv(y), iv(z));
        let vector = |x: f64, y: f64, z: f64| point(x, y, z) - Point3::origin();
        // The frame's axes are the coordinate ones, turned: exact, and no
        // component of the normal is the axis's.
        let frame = geom::Frame::new(
            point(3.0, -1.0, 2.0),
            vector(0.0, 1.0, 0.0),
            vector(0.0, 0.0, 1.0),
        );
        let ring = geom::RingTorus::fixture(iv(2.0), iv(0.5), geom_core::Tol::witness());
        let offset = iv(0.75);
        let carrier = Curve3::Spiric {
            frame,
            ring,
            offset,
        };
        let plane = stated_plane(&carrier).unwrap();
        assert!(
            certified_hi((plane.point.z - iv(2.75)).abs()) < 1e-14
                && certified_hi((plane.normal - vector(0.0, 0.0, 1.0)).norm()) < 1e-14,
            "{plane:?}"
        );
        let (t0, t1) = (iv(-0.4), iv(1.7));
        let mut senses = Vec::new();
        for forward in [true, false] {
            let edge = LoopEdge::hand_built(carrier.clone(), t0, t1, forward, 0, 1);
            let mut betas = Vec::new();
            for about in [point(3.0, 0.0, 2.75), point(-1.0, 4.0, 9.0)] {
                let centre = frame.origin() - about;
                let axis = frame.axis();
                let normal = frame.u_ref();
                let [x, y, z] = spiric_vector_area(
                    &SpiricEdgeQ {
                        centre: [centre.x, centre.y, centre.z],
                        axis: [axis.x, axis.y, axis.z],
                        normal: [normal.x, normal.y, normal.z],
                        major: iv(2.0),
                        minor: iv(0.5),
                        offset,
                        t0,
                        t1,
                        forward,
                    },
                    256,
                );
                let planar = planar_edge_area(&edge, about).unwrap();
                let rest = Vec3::new(x, y, z) - planar.chord;
                for off in [rest.x, rest.y] {
                    assert!(
                        certified_lo(off) <= 0.0 && certified_hi(off) >= 0.0,
                        "off the normal: {rest:?}"
                    );
                }
                assert!(
                    certified_hi(rest.z) - certified_lo(rest.z) < 1e-2,
                    "{rest:?}"
                );
                assert!(
                    certified_lo(planar.bulge) <= certified_lo(rest.z)
                        && certified_hi(rest.z) <= certified_hi(planar.bulge),
                    "{rest:?} past {:?}",
                    planar.bulge
                );
                betas.push(rest.z);
            }
            assert!(
                certified_lo(betas[0]) <= certified_hi(betas[1])
                    && certified_lo(betas[1]) <= certified_hi(betas[0]),
                "one area about either point: {betas:?}"
            );
            senses.push(betas[0]);
        }
        let (along, against) = (senses[0], senses[1]);
        assert!(
            certified_lo(along * against) < 0.0
                && certified_hi(along * against) < 0.0
                && certified_hi((along + against).abs()) < 1e-2,
            "the area changes sign with the traversal: {along:?}, {against:?}"
        );
    }

    /// **An edge read about its own start is the same vector area, and keeps
    /// its own width far from the point**: a cubic about a point 800 m off
    /// it, traversed either way, with stored vertices and without, against
    /// [`loop_vector_area`]'s one reading.
    /// Its own is at least eight times narrower there in every component.
    #[test]
    fn an_edge_far_from_the_point_is_levered_by_its_chord_alone() {
        use geom_core::interval::{certified_hi, certified_lo};
        let iv = Interval::from_f64;
        let point = |x: f64, y: f64, z: f64| Point3::new(iv(x), iv(y), iv(z));
        let carrier = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(
                geom_core::spline::Knots::from(
                    geom_core::spline::KnotVector::clamped(
                        vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0],
                        3,
                    )
                    .unwrap(),
                )
                .fixture_at(geom_core::Real::from_f64),
                vec![
                    point(0.1, 0.2, 0.3),
                    point(1.1, 2.3, 0.7),
                    point(2.7, 0.4, 1.9),
                    point(3.1, 1.7, 0.6),
                    point(4.9, 0.8, 1.2),
                    point(5.3, 2.1, 0.4),
                ],
                vec![iv(1.0); 6],
            )
            .unwrap(),
        ));
        let far = point(600.3, -300.7, 400.1);
        // Alone, and between vertices that stand a millimetre off its ends,
        // which the closing segments join.
        let ends = [point(0.1, 0.201, 0.3), point(5.301, 2.1, 0.399)];
        for (forward, stated) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut edge = LoopEdge::hand_built(carrier.clone(), iv(0.0), iv(1.0), forward, 0, 1);
            if stated {
                let [a, b] = ends;
                let table = if forward { [a, b] } else { [b, a] };
                edge.vertices = Some(super::super::VertexPoints(table.into()));
            }
            let own = edge_vector_area(&edge, far).unwrap();
            let direct = loop_vector_area(core::slice::from_ref(&edge), far).unwrap();
            for (own, direct) in [(own.x, direct.x), (own.y, direct.y), (own.z, direct.z)] {
                let width = |x: Interval| certified_hi(x) - certified_lo(x);
                assert!(
                    certified_lo(own) <= certified_hi(direct)
                        && certified_lo(direct) <= certified_hi(own),
                    "{own:?} and {direct:?}"
                );
                assert!(
                    8.0 * width(own) <= width(direct),
                    "{:e} against {:e}",
                    width(own),
                    width(direct)
                );
            }
        }
    }

    /// **A constant weight is the polynomial arm's**: the cubic on one
    /// net with every weight `2` integrates to the unit-weight curve's
    /// area to the bit (a power of two scales the homogeneous
    /// evaluation exactly). At `3` and `0.1` it agrees to a few ulps
    /// and no closer: the arm evaluates through the rational
    /// evaluator, whose `Σ Nᵢ·c·Pᵢ / Σ Nᵢ·c` rounds once more than the
    /// unit net's. A net whose weights vary refuses as the rational
    /// carrier this arm does not integrate, and the certified lane
    /// ([`super::super::rational_rim`]) encloses it: its bracket holds a
    /// composite Simpson reference on the definition.
    #[test]
    fn a_constant_weight_carrier_integrates_as_its_polynomial() {
        use geom_core::spline::KnotVector;
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let area = |weights: Vec<f64>| {
            let curve = NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![p(0.0, 0.0), p(1.0, 2.0), p(2.0, 0.0), p(3.0, 1.0)],
                weights,
            )
            .unwrap();
            nurbs_vector_area(&curve, 0.1, 0.9, p(0.5, -1.0))
        };
        let unit = area(vec![1.0; 4]).unwrap();
        let twos = area(vec![2.0; 4]).unwrap();
        assert_eq!(
            [twos.x, twos.y, twos.z].map(f64::to_bits),
            [unit.x, unit.y, unit.z].map(f64::to_bits),
            "weights 2: {twos:?}, unit: {unit:?}"
        );
        for c in [3.0, 0.1] {
            let got = area(vec![c; 4]).unwrap();
            assert!(
                got.x == 0.0
                    && got.y == 0.0
                    && (got.z - unit.z).abs() <= 16.0 * f64::EPSILON * unit.z.abs(),
                "weights {c}: {got:?}, unit: {unit:?}"
            );
        }
        assert!(
            matches!(
                area(vec![1.0, 2.0, 2.0, 1.0]),
                Err(PropsError::Unimplemented)
            ),
            "a varying weight vector is rational"
        );
        let rational = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![p(0.0, 0.0), p(1.0, 2.0), p(2.0, 0.0), p(3.0, 1.0)],
            vec![1.0, 2.0, 2.0, 1.0],
        )
        .unwrap();
        let reference = p(0.5, -1.0);
        let simpson = {
            let g = |t: f64| {
                let (q, d) = rational.ders1(t);
                0.5 * ((q - reference).cross(d)).z
            };
            let (m, lo, hi) = (1 << 16, 0.1, 0.9);
            let h = (hi - lo) / f64::from(m);
            let inner: f64 = (1..m)
                .map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * g(lo + f64::from(i) * h))
                .sum();
            (g(lo) + g(hi) + inner) * h / 3.0
        };

        use geom_core::interval::certification::Certification;
        use geom_core::test_support::RawEnds as _;
        let iv = super::super::bracket::pt;
        let lane = super::super::rational_rim::rational_edge_q(
            &rational.fixture_at(iv),
            iv(0.1),
            iv(0.9),
            true,
            Point3::new(iv(0.5), iv(-1.0), iv(0.0)),
        )
        .unwrap();
        let (z, _) = super::super::rational_rim::rational_vector_area_split(&lane, 128);
        assert!(
            z[2].lo() <= simpson && simpson <= z[2].hi() && z[2].width() < 1e-9,
            "the certified lane holds the rational carrier's area: {:?} ∌ {simpson}",
            z[2]
        );
    }

    /// **[`vector_area_reads`] is the set [`loop_vector_area`] reads**:
    /// on a line, a circle, an ellipse, a polynomial spline of degree 2
    /// and of degree 5, a rational one, and a polynomial one of degree 6,
    /// the predicate answers exactly where the integral does.
    #[test]
    fn the_predicate_answers_where_the_integral_reads() {
        use geom_core::spline::KnotVector;
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let spline = |degree: usize, weights: Vec<f64>| {
            let n = weights.len();
            let mut knots = vec![0.0; degree + 1];
            knots.extend(vec![1.0; degree + 1]);
            assert_eq!(n, degree + 1);
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(
                    KnotVector::clamped(knots, degree).unwrap(),
                    (0..n).map(|i| p(i as f64, (i % 2) as f64)).collect(),
                    weights,
                )
                .unwrap(),
            ))
        };
        let carriers = [
            (
                Curve3::line(
                    p(0.0, 0.0),
                    geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
                ),
                true,
            ),
            (
                Curve3::circle(
                    p(0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    geom_core::Size::fixture(1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                true,
            ),
            (
                Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(
                        p(0.0, 0.0),
                        Vec3::new(0.0, 0.0, 1.0),
                        Vec3::new(1.0, 0.0, 0.0),
                    ),
                    geom_core::Size::fixture(2.0),
                    geom_core::Size::fixture(1.0),
                )),
                true,
            ),
            (spline(2, vec![1.0; 3]), true),
            (spline(5, vec![1.0; 6]), true),
            (spline(2, vec![1.0, 2.0, 1.0]), false),
            (spline(6, vec![1.0; 7]), false),
        ];
        for (carrier, reads) in carriers {
            let edge = LoopEdge::hand_built(carrier.clone(), 0.0, 1.0, true, 0, 0);
            let integral = loop_vector_area(core::slice::from_ref(&edge), p(0.5, -1.0));
            assert_eq!(vector_area_reads(&carrier), reads, "{carrier:?}");
            assert_eq!(integral.is_ok(), reads, "{carrier:?}: {integral:?}");
        }
    }

    fn line_edge(a: Point3<f64>, b: Point3<f64>, forward: bool) -> LoopEdge<f64> {
        let d = b - a;
        let len = d.norm();
        LoopEdge::hand_built(
            Curve3::line(a, geom::stated_direction(d * (1.0 / len))),
            0.0,
            len,
            forward,
            0,
            0,
        )
    }

    #[test]
    fn unit_square_vector_area_is_z() {
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let edges = vec![
            line_edge(p(0.0, 0.0), p(1.0, 0.0), true),
            line_edge(p(1.0, 0.0), p(1.0, 1.0), true),
            line_edge(p(1.0, 1.0), p(0.0, 1.0), true),
            line_edge(p(0.0, 1.0), p(0.0, 0.0), true),
        ];
        let va = loop_vector_area(&edges, Point3::new(5.0, -3.0, 2.0)).unwrap();
        assert!((va.x).abs() < 1e-12 && (va.y).abs() < 1e-12);
        assert!((va.z - 1.0).abs() < 1e-12);
    }

    #[test]
    fn full_circle_vector_area_is_pi_r_squared_axis() {
        let r = 2.0;
        let e = LoopEdge::hand_built(
            Curve3::circle(
                Point3::new(1.0, 2.0, 3.0),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(r),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            0.0,
            core::f64::consts::TAU,
            true,
            0,
            0,
        );
        let va = loop_vector_area(core::slice::from_ref(&e), Point3::origin()).unwrap();
        assert!((va.z - core::f64::consts::PI * r.powi(2)).abs() < 1e-12);
        assert!(va.x.abs() < 1e-12 && va.y.abs() < 1e-12);
    }

    #[test]
    fn reversed_traversal_negates() {
        let a = Point3::new(0.0, 0.0, 0.0);
        let b = Point3::new(1.0, 0.0, 0.0);
        let f = loop_vector_area(&[line_edge(a, b, true)], Point3::new(0.0, 1.0, 0.0)).unwrap();
        let r = loop_vector_area(&[line_edge(a, b, false)], Point3::new(0.0, 1.0, 0.0)).unwrap();
        assert_eq!(f.z.to_bits(), (-r.z).to_bits());
    }

    /// **A conic arc's length term is its own stretch's**: a circle's is
    /// `R·|Δ|` to the bit, and an ellipse arc about the end of its long
    /// axis, where it runs at its smaller semi-axis, is charged within a
    /// tenth of an inscribed polygon's length, where the larger semi-axis
    /// times the span is fifty times it; a whole turn within a fifth.
    #[test]
    fn a_conic_arcs_length_term_is_its_own_stretchs() {
        let (o, z, x) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let (r, span) = (2.5, (0.3, 1.7));
        let SegmentTerm { length, .. } = closed_segment_term(
            (&Curve3::circle(o, z, geom_core::Size::fixture(r), x), span),
            true,
        )
        .unwrap();
        assert_eq!(length.to_bits(), (r * (span.1 - span.0)).to_bits());
        let (a, b) = (100.0, 1.0);
        let flat = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(o, z, x),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ));
        for ((t0, t1), slack) in [
            ((-0.01, 0.01), 1.1),
            ((3.1, 3.2), 1.1),
            ((0.0, core::f64::consts::TAU), 1.2),
        ] {
            let SegmentTerm { length, .. } = closed_segment_term((&flat, (t0, t1)), false).unwrap();
            let at = |k: u32| flat.eval(t0 + (t1 - t0) * f64::from(k) / 4096.0);
            let polygon: f64 = (0..4096).map(|k| (at(k + 1) - at(k)).norm()).sum();
            assert!(
                polygon <= length && length < slack * polygon,
                "{t0}..{t1}: the bound {length} against an inscribed polygon's {polygon}"
            );
        }
    }
}
