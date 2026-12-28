//! **A critical point of `φ` decided** (C5): a box about a cell the
//! regularity sweep reads neither excluded nor regular, its zero of `∇φ`
//! isolated by the Krawczyk operator and decided by its Hessian and its
//! value.
//!
//! On a box `X` of the wall's chart, `∇φ = (∇f(S)·S_u, ∇f(S)·S_v)` and
//! its Jacobian, `φ`'s Hessian
//! `φ_ab = S_aᵀ ∇²f S_b + ∇f·S_ab`, are enclosed through the wall's jet
//! over `X` (`crate::ssi::node::jet`: each span cell's Bernstein nets cut
//! to `X`, each read as its coefficients' hull) and the partner's form, its
//! gradient and its Hessian over the box of `S(X)` (a plane's `∇f` is
//! its unit normal and its `∇²f` zero). With `m` the box's middle and `Y`
//! the inverse of the Hessian's midpoint,
//! `K = m − Y·∇φ(m) + (I − Y·∇²φ(X))·(X − m)` holds every zero of `∇φ` in
//! `X`, and where `K` lies strictly inside `X` it holds one: **existence**
//! is what containment proves, and with it every matrix in `∇²φ(X)` is
//! invertible, so the zero is the only one (`crate::krawczyk`'s operator,
//! two dimensions down). Without it, a box over a regular stretch where
//! `∇φ` is small but nowhere zero would be read as a critical point that
//! is not there. A box `K` does not fit is cut to `K ∩ X` and read again,
//! a fixed number of times; each cut keeps every zero of the first box,
//! so the one zero found is the first box's only one.
//!
//! The point found is then decided:
//!
//! - **its value**, `φ` over the final box in metres, read on a ceiling
//!   against the band (`NurbsSectionRead::CriticalValue`): decided zero, the point
//!   is a tangency decided Zero; past the band, it is not shown within
//!   it, which is no proof that it is off the partner (the ceiling is the
//!   value's greatest magnitude over the box), so the sweep halves the
//!   cell on; in band, it is not decided and the sweep declines;
//! - **its Hessian's determinant** over the final box: positive, a definite
//!   Hessian, a **touch**; negative, an indefinite one, a **node**, the
//!   arcs of the section crossing there; straddling zero, the sweep
//!   declines.
//!
//! An empty `K ∩ X` proves `∇φ` has no zero in `X`, but not that the
//! cell's slope is read off the band, so the sweep reads such a box as it
//! reads one where nothing is proved: it halves the cell on.
//!
//! A box over a knot reads the jets of every span it touches, hulled, so
//! a box at a knot reads a hull the Krawczyk test may not fit, and its
//! cell is halved on.
//!
//! The crease pass's readings live here too, through the same jet: `φ`
//! and its slope along a piece of a crease line ([`along_line`]), and
//! `φ` at a crossing of two ([`at_crossing`]).

use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo, max_bound};
use geom_core::k_stats::Magnitude;
use geom_core::{Band, Bounds, Interval, MarginDiag, Vec3};

use super::Phi;
use crate::ssi::enclose::{JetOrder, NurbsBoxes, UvWindow};
use crate::ssi::exhaust::UvRect;
use crate::ssi::node::Jets;
use crate::ssi::node::{Isolated, Krawczyk, krawczyk, mid, range};
use crate::ssi::section::sign;

pub(in crate::pair_section) use crate::ssi::node::Kind;

/// **A critical point of `φ` decided Zero**: its chart point (the last
/// box's middle), the box that holds it, what it is, and the margin of
/// its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::pair_section) struct Critical {
    /// The chart point.
    pub at: (f64, f64),
    /// The box in which `∇φ` has this one zero.
    pub cell: UvRect,
    /// The widest box centred on the point, up to a share of its piece,
    /// the Krawczyk operator proves holds this one zero of `∇φ`
    /// ([`region`]): the region the point claims, which seeding skips and
    /// accounting reads, and, at a node, the box a march ends on entering
    /// (C5's node end).
    pub region: UvRect,
    /// A touch or a node.
    pub kind: Kind,
    /// The value's margin, decided zero.
    pub margin: MarginDiag,
    /// A node's frame, read off the Hessian enclosure that decided it
    /// ([`NodeFrame`]); `None` at a touch.
    pub node: Option<NodeFrame>,
}

/// **A node as the value lists it** (C5), read off `φ`'s Hessian `H` over
/// the final box `b`, the enclosure that decided the node (`det H < 0`):
/// its point `S(b)`, the wall's unit normal `n = S_u × S_v` there, the
/// two null lines of `H` carried to the wall's tangent plane, the second
/// turned from the first counterclockwise about `n` by less than a half
/// turn, and whether the wall lies on `n`'s side of the partner in the
/// sector between the first line's and the second line's positive rays.
///
/// In the chart, `dᵀHd = a·du² + 2h·du·dv + c·dv²` vanishes on two
/// directions, written homogeneously so no division reads a straddling
/// entry: with `q = −(h + s·√(h² − ac))`, `s` the sign of `h`'s middle,
/// they are `(c, q)` and `(q, a)` (their slopes `q/c` and `a/q`, the
/// quadratic's two roots), each nonzero where `q` is certified off zero.
/// Each is carried to the tangent plane as `S_u·du + S_v·dv`. The turn
/// of the two about `n`, the sign of `H` on the sector's bisector, and
/// the sign of `∇f·n` (which side of the partner `f > 0` is along `n`)
/// are each read as the sign of an enclosure over `b`, as `det H` is;
/// an enclosure that straddles zero leaves the node undecided and the
/// sweep declines. In the sector, a wall point stands `δ` off the partner
/// along `n` and `φ ≈ δ·(∇f·n)`, so the wall is on `n`'s side where `H`'s
/// sign and `∇f·n`'s agree.
#[derive(Clone, Copy, Debug)]
pub(in crate::pair_section) struct NodeFrame {
    /// The node, `S(b)`'s middle.
    pub point: geom_core::Point3<f64>,
    /// The wall's unit normal there.
    pub normal: Vec3<f64>,
    /// The two null lines, unit, in the wall's tangent plane.
    pub lines: [Vec3<f64>; 2],
    /// Whether the wall lies on `normal`'s side of the partner in sector
    /// 0, from `+lines[0]` to `+lines[1]`.
    pub wall_above: bool,
    /// The widest coordinate of `S(b)`, in metres: the node is placed
    /// within the band where this is within its zero (`NurbsSectionRead::NodeBox`).
    pub width: f64,
    /// `S(b)`, enclosed: the box the node lies in, `point` its middle.
    pub image: crate::ssi::enclose::Box3,
}

impl NodeFrame {
    /// **The frame placed on the world's grid about `grid`** (`ssi::pose`,
    /// the write-back rule): its box widened outward to the grid
    /// ([`crate::ssi::pose::Anchor::snapped_box`]), its point that box's
    /// middle on the grid, which the box still holds, and its width the
    /// box's; `None` where the box lies outside the anchor's reach. The
    /// world's own anchor moves nothing.
    pub(in crate::pair_section) fn on_grid(self, grid: crate::ssi::pose::Anchor) -> Option<Self> {
        if grid.is_world() {
            return Some(self);
        }
        let image = grid.snapped_box(self.image)?;
        let point = grid.snapped(geom_core::Point3::new(
            mid(image.x),
            mid(image.y),
            mid(image.z),
        ))?;
        Some(Self {
            point,
            width: width_of(image),
            image,
            ..self
        })
    }
}

/// The widest side of `image`, in metres; NaN (which `listed` refuses,
/// `NurbsSectionRead::NodeBox`) unless every side certifies: the rational net's point
/// divides by its weight sum.
fn width_of(image: crate::ssi::enclose::Box3) -> f64 {
    let coords = [image.x, image.y, image.z];
    coords.iter().map(|i| i.width()).fold(0.0, max_bound)
}

impl PartialEq for NodeFrame {
    /// Bit for bit, on what the frame reads: its point, normal, lines,
    /// side and width. Its `image` is the box those were read from and is
    /// no part of the reading, so it is not compared.
    fn eq(&self, other: &Self) -> bool {
        let bits = |f: &Self| {
            let Self {
                point,
                normal,
                lines: [l0, l1],
                wall_above,
                width,
                image: _,
            } = *f;
            (
                [
                    point.x, point.y, point.z, normal.x, normal.y, normal.z, l0.x, l0.y, l0.z,
                    l1.x, l1.y, l1.z, width,
                ]
                .map(f64::to_bits),
                wall_above,
            )
        };
        bits(self) == bits(other)
    }
}

/// **`φ` along a crease line**, over the stretch `(u, v)` of it (one of
/// the two a point): `φ` there in metres, a floor on its distance,
/// signed; and the line's slope off the partner, `∇f·S_d` over
/// `sup‖∇f‖·sup‖S_d‖`, `d` the line's own direction (`along_u`), a
/// derivative continuous across the crease. Read through the wall's jet
/// at the stretch, so the derivative is the line's own and not the
/// cell's beside it.
pub(super) fn along_line(
    jets: &Jets<'_>,
    phi: Phi<'_>,
    (u, v): (Interval, Interval),
    along_u: bool,
) -> (Interval, Interval) {
    let (jet, phi) = crate::ssi::node::seated_jet(jets, phi, (u, v), JetOrder::First);
    let p = Vec3::new(jet.point.x, jet.point.y, jet.point.z);
    let d = if along_u { jet.du } else { jet.dv };
    let q = phi.framed(crate::ssi::enclose::Box3 {
        x: p.x,
        y: p.y,
        z: p.z,
    });
    let (metres, g, d) = (
        phi.floor_metres(phi.value(q), q),
        phi.frame_gradient(q),
        phi.frame_vector(d),
    );
    let norm = |w: Vec3<Interval>| {
        Interval::point(certified_hi(Certification::sqrt(
            w.x.sqr() + w.y.sqr() + w.z.sqr(),
        )))
    };
    (metres, super::sine(g, norm(g), d, norm(d)))
}

/// **`φ` at a crossing of two crease lines**, the point `(u, v)`: in
/// metres, a floor on its distance, signed, as [`along_line`] reads it,
/// off the wall's point alone.
pub(super) fn at_crossing(
    boxes: &NurbsBoxes<'_, f64>,
    phi: Phi<'_>,
    (u, v): (f64, f64),
) -> Interval {
    let chart = crate::ssi::enclose::ChartPhi(phi);
    let at = UvWindow::new(u, u, v, v);
    let seated = chart.seat(boxes, at);
    let phi = &*seated.form;
    let q = phi.framed(at.map_or_else(crate::ssi::enclose::refused_box, |w| {
        seated.boxes.points_box(w)
    }));
    phi.floor_metres(phi.value(q), q)
}

/// **What the sweep reads of a cell's critical point** ([`decide`]).
#[derive(Clone, Debug)]
pub(super) enum Point {
    /// A critical point decided Zero, not yet in the sweep's list.
    Decided(Box<Critical>),
    /// Nothing decided here: no zero proved alone in the box, a zero
    /// not shown within the band, one a region already listed holds, one
    /// whose box was still narrowing at the operator's last round (its
    /// point and frame are read over the box it settles to, from a
    /// narrower cell), or a node whose frame does not read over that box.
    Open,
    /// A zero proved alone, its value in band but not decided zero, or a
    /// node whose distance from a cone's apex is, at this chart point: the
    /// band's escalation.
    InBand((f64, f64), geom_core::Indeterminate),
    /// A zero proved alone but not decided otherwise, at this chart point.
    Undecided((f64, f64)),
    /// A node decided within the band of a cone's apex: its frame's side
    /// is `∇f`'s, which has no direction there, and it is not listed.
    Apex,
}

/// **The critical point in `x` read** (module docs): `x` lies inside
/// `piece`, one piece of the rectangle between its creases, over which
/// `∇φ` is continuous; `known` are the points decided so far, a zero one
/// of whose regions holds already listed.
pub(super) fn decide(
    jets: &Jets<'_>,
    phi: Phi<'_>,
    (x, piece): (UvRect, UvRect),
    band: Band,
    known: &[Critical],
) -> Point {
    let d = match crate::ssi::node::isolate(jets, phi, x, band) {
        Isolated::NoZero | Isolated::Unproved | Isolated::Unsettled(_) | Isolated::NotWithin => {
            return Point::Open;
        }
        Isolated::InBand(at, why) => return Point::InBand(at, why),
        Isolated::Undecided(at) => return Point::Undecided(at),
        Isolated::Decided(d) => d,
    };
    let b = d.last;
    let side = |i: Interval| (certified_lo(i), certified_hi(i));
    let rect = |b: [Interval; 2]| UvRect {
        u: side(b[0]),
        v: side(b[1]),
    };
    let at = (mid(b[0]), mid(b[1]));
    if known.iter().any(|k| rect(b).contained_in(k.region)) {
        return Point::Open;
    }
    let node = match d.kind {
        Kind::Touch => None,
        Kind::Node => {
            let p = crate::ssi::node::jet(jets, b[0], b[1], JetOrder::Point).point;
            let q = phi.framed(crate::ssi::enclose::Box3 {
                x: p.x,
                y: p.y,
                z: p.z,
            });
            match phi.off_apex(q, band) {
                Ok(Magnitude::Positive) => {}
                Ok(Magnitude::Zero) => return Point::Apex,
                Err(why) => return Point::InBand(at, why),
            }
            match node_frame(jets, phi, b, d.hessian) {
                Some(frame) => Some(frame),
                None => return Point::Open,
            }
        }
    };
    Point::Decided(Box::new(Critical {
        at,
        cell: rect(b),
        region: rect(region(jets, phi, at, b, piece)),
        kind: d.kind,
        margin: d.margin,
        node,
    }))
}

/// The most times the region's half-width is halved from its cap (D9, a
/// fixed rule): enough to carry it from the cap to a box a few ulps of a
/// unit chart wide, the width a point is contracted to at ε 1e-12.
// work-bound: construction — the box reached is the point's region
const REGION_ROUNDS: u32 = 64;

/// The widest a region's half-width is, as a fraction of its piece's
/// narrower side (so a region is at most a sixteenth of it wide), so the
/// regions of two points in one piece stay apart unless the points are
/// that close, where the sweep declines ([`super::Declined::Overlap`]).
const REGION_SHARE: f64 = 1.0 / 32.0;

/// **A point's region** (C5): the widest square of the chart centred on
/// `at`, its half-width [`REGION_SHARE`] of `piece`'s narrower side
/// halved until it lies strictly inside `piece` and the Krawczyk operator
/// proves it holds one zero of `∇φ` (`K` strictly inside it), which is
/// then the point, since the square holds `last`. A function of the point and its piece alone, not of
/// the box that found it. Where no square down to `last`'s width is
/// proved, `last`, the box the point was contracted to, which holds it
/// and no other zero.
fn region(
    jets: &Jets<'_>,
    phi: Phi<'_>,
    at: (f64, f64),
    last: [Interval; 2],
    piece: UvRect,
) -> [Interval; 2] {
    let narrowest = 0.5 * max_bound(last[0].width(), last[1].width());
    let mut half = REGION_SHARE * (piece.u.1 - piece.u.0).min(piece.v.1 - piece.v.0);
    for _ in 0..REGION_ROUNDS {
        // Not below: a box that does not certify has no width to stop at.
        if matches!(
            half.partial_cmp(&narrowest),
            None | Some(core::cmp::Ordering::Less)
        ) {
            break;
        }
        let (u, v) = ((at.0 - half, at.0 + half), (at.1 - half, at.1 + half));
        let holds = |s: Interval, l: Interval| {
            s.ends()
                .zip(l.ends())
                .is_some_and(|(s, l)| s.lo() <= l.lo() && l.hi() <= s.hi())
        };
        if u.0 > piece.u.0
            && u.1 < piece.u.1
            && v.0 > piece.v.0
            && v.1 < piece.v.1
            && let (Some(bu), Some(bv)) = (range(u), range(v))
            && holds(bu, last[0])
            && holds(bv, last[1])
            && matches!(krawczyk(jets, phi, [bu, bv]), Some(Krawczyk::Meet(_, true)))
        {
            return [bu, bv];
        }
        half *= 0.5;
    }
    last
}

/// **A node's frame** ([`NodeFrame`]) over the final box `b`, from the
/// Hessian enclosure `h` that decided it; `None` where any sign it reads
/// straddles zero.
fn node_frame(
    jets: &Jets<'_>,
    phi: Phi<'_>,
    b: [Interval; 2],
    h: [[Interval; 2]; 2],
) -> Option<NodeFrame> {
    let jet = crate::ssi::node::jet(jets, b[0], b[1], JetOrder::First);
    let (su, sv) = (jet.du, jet.dv);
    let n = su.cross(sv);
    let (a, hh, c) = (h[0][0], h[0][1], h[1][1]);
    let root = Certification::sqrt(hh.sqr() - a * c);
    let s = if mid(hh) >= 0.0 {
        Interval::point(1.0)
    } else {
        Interval::point(-1.0)
    };
    let q = Interval::point(0.0) - (hh + s * root);
    sign(q)?;
    let chart = [[c, q], [q, a]];
    let norm = |w: Vec3<Interval>| Certification::sqrt(w.x.sqr() + w.y.sqr() + w.z.sqr());
    let world = chart.map(|[du, dv]| su * du + sv * dv);
    let length = world.map(norm);
    if !length.iter().all(|l| sign(*l) == Some(true)) {
        return None;
    }
    let unit = [world[0] / length[0], world[1] / length[1]];
    // Order the lines so the second turns from the first counterclockwise
    // about `n` by less than a half turn.
    let turn = sign(unit[0].cross(unit[1]).dot(n))?;
    let (first, second) = if turn { (0, 1) } else { (1, 0) };
    // `H` on the sector's bisector, in the chart.
    let d = [
        chart[first][0] / length[first] + chart[second][0] / length[second],
        chart[first][1] / length[first] + chart[second][1] / length[second],
    ];
    let on_bisector = a * d[0].sqr() + Interval::point(2.0) * hh * d[0] * d[1] + c * d[1].sqr();
    let sector = sign(on_bisector)?;
    let box3 = crate::ssi::enclose::Box3 {
        x: jet.point.x,
        y: jet.point.y,
        z: jet.point.z,
    };
    let along = sign(phi.gradient(phi.framed(box3)).dot(n))?;
    let point = geom_core::Point3::new(mid(jet.point.x), mid(jet.point.y), mid(jet.point.z));
    let f64_unit = |w: Vec3<Interval>| Vec3::new(mid(w.x), mid(w.y), mid(w.z)).normalize();
    Some(NodeFrame {
        point,
        normal: f64_unit(n),
        lines: [f64_unit(unit[first]), f64_unit(unit[second])],
        wall_above: sector == along,
        width: width_of(box3),
        image: box3,
    })
}
