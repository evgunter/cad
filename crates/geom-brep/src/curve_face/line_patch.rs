//! **A line against a spline patch** ([`super::Door::SplineFace`]'s line
//! arm): the line's crossings of the chart, each held in a rectangle of
//! the chart it alone crosses, read by signs of Bernstein coefficients at
//! the scalar.
//!
//! # The residuals
//!
//! The line `q + t·d` is the meet of two planes through it, with unit
//! normals `n₁`, `n₂` and `n₁ × n₂ = d`. Each plane's residual composed
//! with the chart, `rᵢ = nᵢ·(S − q)`, and the along-line offset
//! `a = d·(S − q)`, are linear in the chart's points: on a cell of the
//! chart's Bézier cut (`crate::pcurve_cache::spline_incidence::Cut`,
//! held about `q`), each is a rational Bernstein form whose coefficients
//! are `nᵢ·Pⱼₖ`, `d·Pⱼₖ` (`Pⱼₖ` the cell's control points less `q`), in
//! metres. Every weight shown positive, each lies in the hull of its
//! coefficients over the cell (the convex-hull property), which is what
//! makes every verdict below sound. The coefficients are computed at the
//! scalar: reals at `f64` with no pad or charge, enclosures at an
//! interval scalar ([`geom_core::Decide`], DESIGN `[simple.conditioned]`).
//!
//! # The regions
//!
//! The walk reads **regions**: a rectangle of the chart and the cut's
//! cells over it, each restricted to its part. A region the walk halves
//! is one cell, halved across its longer way, or across the other where it
//! hardly moves across the line along that
//! ([`geom_core::bisect::halve_along_u`]): a cell on a row that the line runs
//! along stays as long as the row. A region grown about a crossing (below)
//! may hold parts of up to four cells, across the cut's knot lines. Each is
//! decided:
//!
//! - **No crossing** where every coefficient of one residual, over every
//!   part, is decided past the band on one side
//!   (`SplineFaceRead::PastTheBand`): the residual is past the band over
//!   the region, so no point of it is on the line. Any plane through the
//!   line has such a residual, so the two are read and then the region's
//!   own two: the plane that it lies nearest along, seen along the line,
//!   and the one square to that. Or every along-line
//!   coefficient is decided past the band behind the span's start or
//!   ahead of its end (`SplineFaceRead::PastTheEnd`).
//! - **At most one crossing** where the map to the two residuals is shown
//!   one-to-one, in either of two ways. Where the residuals' gradients lie in
//!   cones apart (`LinePatchRead::Cone`): the hulls of the quotient-rule
//!   numerators `w·∂N − N·∂w` (the gradient times `w²`, whose sign it is
//!   since `w > 0`), met over every part, bound each gradient to a box,
//!   and the determinant of every pair of box corners is proved one side
//!   of zero ([`geom_core::k_stats::prove`]): exactly, on the cut's net as
//!   the scalar holds it, the cut's own inequality, which no tolerance
//!   governs. The determinant is multilinear in the corners, so it holds
//!   that sign over the boxes, and over positive multiples of their
//!   points (each part's numerators are its gradients times `w²`, over
//!   its largest weight squared, by its rectangle's sides: all positive).
//!   Two points of the region the map `(r₁, r₂)` sends to one value would
//!   give, on the chord `e` between them (the region is a rectangle, so
//!   it holds the chord), `∫ ∇rᵢ·e = 0` for each residual, continuous
//!   across the parts and smooth on each: the integrals `ḡᵢ = ∫ ∇rᵢ` are
//!   both normal to `e`, so parallel, yet `det(ḡ₁, ḡ₂)` is the double
//!   integral of `det(∇r₁(s), ∇r₂(t))`, every integrand of the boxes' one
//!   sign. The map is one-to-one on the region, and the sign is
//!   `d·(S_u × S_v)` there, the crossing's incidence.
//!   Or where the partials turn together (`LinePatchRead::Turning`): the
//!   matrix of the two gradients, times one fixed matrix, is shown definite
//!   over the region (`Walk::turn_together`, which holds the proof). On a
//!   chart whose two directions run nearly along each other (a screw's
//!   wall, whose sections and helices meet at about the angle that it
//!   climbs at), the cones are apart only where neither gradient turns by
//!   that angle, on regions that may be narrower than the band; there the
//!   two turn together, and by less than a right angle or so is enough.
//! - **Exactly one** where, one-to-one, the image of the region's
//!   boundary under `(r₁, r₂)` winds round the origin, read by the parity
//!   of a ray from it ([`boundary_parity`]): the boundary's rows (each
//!   part's rows on the region's sides, each a rational Bézier curve in
//!   the plane) crossing the ray an odd number of times. A row is read off
//!   its coefficients' signs, each decided past the band: clear of the ray
//!   where its offset across it is of one sign or its reach along it
//!   behind, crossed as its ends' sides say where its reach is ahead,
//!   halved otherwise (`LinePatchRead::Winding`). One-to-one, the
//!   boundary is a Jordan curve and the region its inside, so an odd
//!   count is the one crossing, and an even one none. The boundary is
//!   read past the band, not by exact signs: a crossing on a halving's
//!   cut lies on both halves' boundaries, and an exact sign rounded there
//!   reads it out of both.
//! - **Near**: one-to-one, its boundary within the band of the line. Its
//!   crossing, if any, lies near its side, so it is **grown** by half its
//!   size each way, inside the chart's domain and across the cut's knot
//!   lines, and the grown region is read again. A grown region that holds
//!   a crossing **claims** its rectangle: a cell inside a claim is not
//!   read, and a crossing whose region overlaps a claim is counted only
//!   where the overlap is shown to hold none.
//! - **Within the band**: a region not decided with no coefficient of one
//!   of the two residuals shown past the band (the other not of one sign, or it
//!   would be clear). Where every one of them is decided within it, the
//!   region holds a point on one plane within the band of the other, so
//!   within the band of the line: a graze, a crease, or a crossing no
//!   region of this size reads. One undecided may be past it, and the
//!   refusal rests on that one. A stretch either way, read no further. A
//!   near cell is grown first, and is a stretch only where its growth
//!   reads nothing.
//! - **Anything else** is halved, down to the floor (a cell no wider than
//!   half the band's zero), where it is a stretch. A cell still wider after
//!   [`CELL_DEPTH`] halvings is a stretch too, on that cap
//!   ([`Unsettled::Spent`]): the floor is asked first, so one that met both
//!   says the floor.
//!
//! A crossing found is **narrowed**, part by part (a half, then the other
//! way, then at three eighths; across a grown region's knot lines, a
//! cell's part), until its along-line coefficients' spread is not decided
//! past the band (`LinePatchRead::Narrow`) or no part can be shown to
//! hold it. A part of a one-to-one region is one-to-one, so its cone is
//! not read again.
//!
//! The narrowed region is then **closed on**: cut the same ways, each
//! part's sides read by proved signs
//! (`LinePatchRead::NarrowClear`, `LinePatchRead::NarrowWinding`),
//! keeping the part shown to hold the crossing while every other is
//! shown clear of it. Where a residual vanishes is no question the band
//! governs: a part whose every coefficient of one residual is proved one
//! side holds no point of the line, and a part whose boundary winds
//! round the origin by proved signs holds the crossing. It stops where
//! the scalar no longer tells the region's ends apart along the line
//! (`LinePatchRead::NarrowSpread`) or no cut reads so: at `f64` about
//! the resolution of the chart's points, at an enclosure scalar where
//! the members' crossings spread. A crossing on a cut reads in neither
//! part, and that cut is not taken; the band's reading above is what
//! found the crossing, and this one only locates it.
//!
//! Its spread ([`Advance`]) is then decided past the band inside the
//! span, or it is a stretch: a crossing within the band of the span's
//! ends is never reported. The line's parameter at its middle is within
//! half the spread of the crossing's, and the spread is the reach the
//! storing door states for it ([`super::Proposal::along`]).
//!
//! Nothing in a stretch is counted. A decision in the gap of a residual
//! is the stretch's diagnostics; a cell whose weights are not shown
//! positive is a refusal of the whole reading, and so is a walk past the
//! cells it may visit ([`CELL_VISITS`]), whatever stretches it had: the
//! cells it left unread are why the rest of the line is not read. Every
//! test on the way is one-sided and leaves nothing
//! ([`geom_core::k_stats::one_sided`]); a refusal leaves what sent the walk
//! to it, so one that leaves nothing undecided holds at every member of a
//! box.
//!
//! The crossings are found where the chart is, with no reading of the
//! face's trim: the trim is the reader's, on each crossing's rectangle.
//! Two crossings within the band of each other are read by the table's
//! placement ([`super::cross::place`]).
//!
//! **A crossing's parameter is the middle of a bracket**, computed at the
//! scalar: at a dual its tangent is the bracket's, not the crossing's. It
//! may be decided on (ordered, placed against the span's ends); it is not
//! a value the body may store.

use crate::curve_face::spline_face::SplineFaceRead;
use geom::NurbsSurface;
use geom_core::SizedPass;
use geom_core::bisect::halve_along_u;
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    OneSided, Wanting, decide, one_sided, prove_one_sided, rests_on_the_last, search_step,
};
use geom_core::spline::pieces::{binomial_pairs, binomials};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Indeterminate, Interval, Margin, Point3, Real, Sign, Vec3};

use crate::curve_pair::MeetFault;
use crate::pcurve_cache::spline_incidence::{Cell, Control, Cut, Fraction};
use crate::roots::Unsettled;

geom_core::decisions! {
    /// What a line's crossings of a spline patch read, region by region.
    pub enum LinePatchRead {
        /// The gradients of a region lie in cones apart.
        Cone,
        /// The partials of a region turn together.
        Turning,
        /// A boundary row's side of the parity ray.
        Winding,
        /// A crossing is placed within the band along the line.
        Narrow,
        /// A part of a crossing's region stands off the line.
        NarrowClear,
        /// A boundary row's side of the parity ray, on a part of a
        /// crossing's region.
        NarrowWinding,
        /// The scalar still tells a region's ends apart along the
        /// line.
        NarrowSpread,
    }
}

/// How many times an undecided cell is halved at most.
///
/// Spending it refuses: a chart's parameters are told apart some twenty
/// halvings further each way, so a patch more than about 2³² floors across
/// comes here with its cells still narrowing. A crossing once found is
/// narrowed under a number of its own ([`NARROW_DEPTH`]). The chart's cell
/// walks' knobs differ by what each walk asks: this one halves until a
/// crossing reads or a region is within the band; `spline_incidence`'s (96,
/// with 4096 visits) halves toward one sample's foot, past the band's zero
/// with headroom; `topo`'s spline face placement's (48 quarterings, 8192
/// visits) quarters, each level two halvings.
// work-bound: cap — the cell is left undecided as `Unsettled::Spent`, and a boolean refuses on the stretch
pub const CELL_DEPTH: usize = 64;

/// How many times a found crossing's cell is halved at most toward the
/// band's escalation (the walk's `narrowed`). The band ends the narrowing
/// first, about forty halvings below a metre-sized cell at ε 1e-9.
///
/// The cell reached holds the crossing, and is the rectangle placed against
/// the trim.
// work-bound: construction — the cell reached is the rectangle placed against the trim
const NARROW_DEPTH: usize = 64;

/// How many times a found crossing's cell is halved at most, on proved
/// signs (the walk's `closed`): 64 each way, past an `f64`'s resolution of
/// a cell, so the scalar's own resolution stops it first.
///
/// Every region returned holds the crossing, and the parameter stored for it
/// is read off the region where the closing stopped.
// work-bound: construction — the parameter stored is read off the region reached
const CLOSE_DEPTH: usize = 2 * 64;
/// The cells one reading may visit: a refusal's cost on a grazing line,
/// which visits the cells along its touch. Measured on the spout's walls
/// at tilts of 1e-3 rad with every cell halved across its longer side
/// (2026-12-21), a reading that answers visits up to ~12 000.
// work-bound: cap — the reading stops as `Unsettled::Spent`, and a boolean refuses on the stretch
pub const CELL_VISITS: usize = 1 << 14;
/// [`CELL_DEPTH`], as the refusal that spends it holds it.
// work-bound: cap — `CELL_DEPTH`, as its refusal holds it
const DEPTH_CAP: Cap = Cap::new(
    &Counted {
        name: "patch_halvings",
        unit: "halvings of a patch's cell",
    },
    CELL_DEPTH,
);
/// [`CELL_VISITS`], as the refusal that spends it holds it.
// work-bound: cap — `CELL_VISITS`, as its refusal holds it
const VISITS_CAP: Cap = Cap::new(
    &Counted {
        name: "patch_cells",
        unit: "cells of a patch",
    },
    CELL_VISITS,
);
/// The cuts a found crossing's cell is narrowed by, in the order tried:
/// across its longer way at the middle, across its shorter way, then the
/// same at three eighths.
const CUTS: [(Fraction, bool); 4] = [
    (Fraction::Half, false),
    (Fraction::Half, true),
    (Fraction::ThreeEighths, false),
    (Fraction::ThreeEighths, true),
];

/// How many times a boundary row is halved at most.
///
/// A row not read there leaves its cell to another ray or to be halved, and
/// the region that a crossing is then found in, whose rectangle is placed
/// against the face's trim, is another.
// work-bound: construction — the crossing is found by another ray or in a halved cell, whose region is the one placed
const ROW_DEPTH: usize = 48;

/// **One crossing of the line with the chart** ([`read_on`]).
#[derive(Clone, Copy, Debug)]
pub struct PatchCrossing<T> {
    /// The line's parameters the crossing's region spans along it,
    /// decided past the band inside the span.
    pub advance: Advance<T>,
    /// The chart rectangle `[u0, u1, v0, v1]` of the region the walk read
    /// it in, which holds it and no other crossing.
    pub rect: [f64; 4],
    /// The sign of `d·(S_u × S_v)` over the region: which way the line
    /// passes the chart's orientation.
    pub incidence: Sign,
}

/// **The line's parameters a found crossing's region spans along it**
/// ([`PatchCrossing::advance`]): the least and greatest of the region's
/// along-line coefficients, which hold the crossing's parameter (the
/// convex-hull property, on a region shown one-to-one whose boundary
/// winds round the line). Narrowed as far as the scalar reads a part's
/// sides (module docs): at `f64` to about the resolution of the chart's
/// points, at an enclosure scalar to where the members' crossings spread.
/// Wider where no part can be shown to hold the crossing.
///
/// Only the walk makes one: that the region holds the crossing, and no
/// other, is the walk's own proof (its cone and its winding), which a
/// reader cannot make again from two parameters, so it is never a pair
/// of numbers a caller states.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct Advance<T> {
    lo: T,
    hi: T,
}

impl<T: Real> Advance<T> {
    /// The least and greatest, ascending.
    pub const fn ends(&self) -> (T, T) {
        (self.lo, self.hi)
    }

    /// The span a row states, as the walk would have narrowed it.
    #[cfg(test)]
    pub(crate) const fn stated(lo: T, hi: T) -> Self {
        Self { lo, hi }
    }
}

/// **A stretch of the line the arm did not read** ([`read_on`]): the line's
/// parameters an unread region spans, and why.
#[derive(Clone, Copy, Debug)]
pub struct Unread<T> {
    /// The region's along-line coefficients' least and greatest.
    pub window: (T, T),
    /// Why.
    pub fault: MeetFault,
}

/// **The arm's refusal** ([`read_on`]).
#[derive(Clone, Debug)]
pub enum PatchRefusal<T> {
    /// The crossings found and the stretches not read. A found crossing's
    /// region overlaps no other's past what it is shown to hold, but may
    /// lie beside or across a stretch: the reader takes the stretches as
    /// windows, which the found meetings in them are taken into.
    Stretches {
        /// The crossings.
        found: Vec<PatchCrossing<T>>,
        /// The unread stretches.
        unread: Vec<Unread<T>>,
    },
    /// The chart does not cut to Bézier cells, a weight is not shown
    /// positive, or the walk ran out of visits: nothing is read.
    Whole(MeetFault),
}

/// The line's frame: its origin, its unit direction and the two unit
/// normals with `n₁ × n₂ = d`.
#[derive(Clone, Copy)]
struct Frame<T: Real> {
    d: Vec3<T>,
    n1: Vec3<T>,
    n2: Vec3<T>,
}

impl<T: Decide> Frame<T> {
    fn of(line: &geom::Line<T>) -> Self {
        let d = line.dir.get();
        // The world axis the line is least along: a choice of plane,
        // which decides nothing.
        let mag = [d.x, d.y, d.z].map(|c| c.abs().value_channel());
        let k = (0..3)
            .min_by(|&a, &b| mag[a].total_cmp(&mag[b]))
            .unwrap_or(0);
        let axis = match k {
            0 => Vec3::new(T::one(), T::zero(), T::zero()),
            1 => Vec3::new(T::zero(), T::one(), T::zero()),
            _ => Vec3::new(T::zero(), T::zero(), T::one()),
        };
        let n1 = d.cross(axis).normalize();
        Self {
            d,
            n1,
            n2: d.cross(n1),
        }
    }
}

/// A cell's control points out of homogeneous form, about the line's
/// origin.
fn points<T: Real>(net: &[Control<T>]) -> impl Iterator<Item = Vec3<T>> + '_ {
    net.iter()
        .map(|h| Vec3::new(h[0] / h[3], h[1] / h[3], h[2] / h[3]))
}

/// **How a coefficient's side is read.** The walk finds a crossing by
/// coefficients decided past the band, so a region within the band of
/// the line is never read clear of it. A found crossing's region is then
/// closed on by proved signs: where a residual vanishes is no question a
/// tolerance governs, and a part whose every coefficient of one residual
/// is proved one side holds no point of the line.
#[derive(Clone, Copy)]
enum Read {
    /// Decided past the band.
    Past(Band),
    /// Proved, on the sign alone.
    Proved,
}

impl Read {
    /// `x`'s side: under `name` past the band, under `proved` on its sign.
    /// Every one is a one-sided test ([`one_sided`]): a region's verdict stands
    /// on sides shown, and one that shows none is cut, or refused with the
    /// reading that it stopped on ([`stretch`]).
    fn side_as<N: geom_core::decision::Names, P: geom_core::decision::Names, T: Decide>(
        self,
        name: N,
        proved: P,
        x: T,
    ) -> OneSided {
        match self {
            Self::Past(band) => one_sided(name, Margin::of(x), band, CUT),
            Self::Proved => prove_one_sided(proved, Margin::sign_of(x), CUT),
        }
    }
}

/// Why a region whose sides are not shown is cut. That a crossing found is
/// there is a proof. That no member of the box is refused is none: one that
/// reads a wider region whole may find it over a claim, and is a stretch where
/// the overlap is not shown empty.
const CUT: &str = "what is shown of a region is true of its parts, and a region refused rests on \
                   what it was not shown; a member refused for an overlap is drawn for in \
                   `a_boxs_crossings_are_every_members`";

/// Why a found crossing's region is cut no further where its ends are not
/// shown apart. What it claims is its rectangle before the cutting.
const HELD: &str = "a member that cuts on has a smaller region about the same crossing; that it is \
                    refused for none is drawn for in `a_boxs_crossings_are_every_members`";

/// **What a region was not shown**, off the record until the region is
/// refused ([`stretch`]).
#[derive(Clone, Copy, Default)]
struct Pending {
    /// Its coefficients' sides against the line and the span's ends in the
    /// band's gap: the refusal is one of these.
    sides: Wanting,
    /// What else kept the walk from an answer here: the cone and the winding
    /// not shown, the narrowing's cuts.
    route: Wanting,
    /// Both, of every region this one was cut from: a member that shows one
    /// of them may have found the crossing there.
    before: Wanting,
}

impl Pending {
    /// All of it, in the order it was read.
    fn all(self) -> Wanting {
        self.before.then(self.sides).then(self.route)
    }
}

/// Every value read on one side ([`Read::side_as`], under `name` past
/// the band or under `proved` on the sign): that side, or `None`, with
/// the first decision in the gap. `None` is a step of the walk
/// ([`search_step`]): the region is read another way, cut or refused.
fn one_side_as<N: geom_core::decision::Names, P: geom_core::decision::Names, T: Decide>(
    name: N,
    proved: P,
    values: impl Iterator<Item = T>,
    read: Read,
    wanting: &mut Wanting,
) -> Option<Sign> {
    search_step(name, || {
        let mut side = None;
        for x in values {
            let at = read.side_as(name, proved, x);
            let shown = at.prunes(SizedPass::NonZero);
            match shown {
                Some(s) if side.is_none_or(|k| k == s) => {
                    side = Some(s);
                }
                Some(_) => return None,
                None => {
                    wanting.note(&at);
                    return None;
                }
            }
        }
        side
    })
}

/// The least and greatest of `values`.
fn hull<T: Real>(values: impl Iterator<Item = T>) -> Option<(T, T)> {
    values.fold(None, |acc, x| match acc {
        None => Some((x, x)),
        Some((lo, hi)) => Some((lo.min(x), hi.max(x))),
    })
}

/// The hull of two hulls.
fn joined<T: Real>(a: Option<(T, T)>, b: (T, T)) -> (T, T) {
    a.map_or(b, |(lo, hi)| (lo.min(b.0), hi.max(b.1)))
}

/// A tensor-product Bernstein form's coefficients, row-major in `u`, of
/// degree `(du, dv)`.
#[derive(Clone)]
struct Form<T> {
    du: usize,
    dv: usize,
    c: Vec<T>,
}

/// One cell's gradients of the two residuals ([`Walk::gradients`]).
type Gradients<T> = [Form<T>; 4];

impl<T: Real> Form<T> {
    fn at(&self, i: usize, j: usize) -> T {
        self.c[i * (self.dv + 1) + j]
    }

    /// The derivative along `u` (`along_u`) or `v`, over the cell's own
    /// unit parameter: degree one lower that way.
    fn derivative(&self, along_u: bool) -> Self {
        let (du, dv) = if along_u {
            (self.du - 1, self.dv)
        } else {
            (self.du, self.dv - 1)
        };
        let degree = if along_u { self.du } else { self.dv };
        let n = T::integer(degree);
        let mut c = Vec::with_capacity((du + 1) * (dv + 1));
        for i in 0..=du {
            for j in 0..=dv {
                let (hi, lo) = if along_u {
                    (self.at(i + 1, j), self.at(i, j))
                } else {
                    (self.at(i, j + 1), self.at(i, j))
                };
                c.push(n * (hi - lo));
            }
        }
        Self { du, dv, c }
    }

    /// The same form's coefficients at one degree more along `u`
    /// (`along_u`) or `v`.
    fn elevated(&self, along_u: bool) -> Self {
        let one = Self {
            du: usize::from(along_u),
            dv: usize::from(!along_u),
            c: vec![T::one(); 2],
        };
        self.times(&one)
    }

    /// The product's coefficients, of the degrees' sums: each the sum of
    /// the factors' products weighted by binomials, over the product's.
    /// Each binomial enters as the integer or its enclosure
    /// ([`binomial_pairs`]), so at an enclosure scalar the coefficients
    /// enclose the exact ones at every degree.
    fn times(&self, other: &Self) -> Self {
        let (du, dv) = (self.du + other.du, self.dv + other.dv);
        let (wu, wv): (Vec<T>, Vec<T>) = (
            binomial_pairs(self.du, other.du),
            binomial_pairs(self.dv, other.dv),
        );
        let mut c = vec![T::zero(); (du + 1) * (dv + 1)];
        for i in 0..=self.du {
            for j in 0..=self.dv {
                for k in 0..=other.du {
                    for l in 0..=other.dv {
                        let w = wu[i * (other.du + 1) + k] * wv[j * (other.dv + 1) + l];
                        let at = (i + k) * (dv + 1) + (j + l);
                        c[at] = c[at] + w * self.at(i, j) * other.at(k, l);
                    }
                }
            }
        }
        let (ou, ov): (Vec<T>, Vec<T>) = (binomials(du), binomials(dv));
        for (line, u) in c.chunks_exact_mut(dv + 1).zip(&ou) {
            for (x, v) in line.iter_mut().zip(&ov) {
                *x = *x / (*u * *v);
            }
        }
        Self { du, dv, c }
    }

    fn less(&self, other: &Self) -> Self {
        Self {
            du: self.du,
            dv: self.dv,
            c: self.c.iter().zip(&other.c).map(|(&a, &b)| a - b).collect(),
        }
    }
}

/// **A region the walk reads** (module docs): a rectangle `[u0, u1, v0,
/// v1]` of the chart and the cut's cells over it, each restricted to its
/// part.
#[derive(Clone)]
struct Region<T> {
    rect: [f64; 4],
    parts: Vec<Cell<T>>,
}

impl<T> Region<T> {
    /// A cell of the cut, or a cell halved from one.
    fn of(cell: Cell<T>) -> Self {
        Self {
            rect: cell.rect,
            parts: vec![cell],
        }
    }

    fn depth(&self) -> usize {
        self.parts.iter().map(|p| p.depth).max().unwrap_or(0)
    }
}

/// What [`Walk::verdict`] makes of one region.
enum Verdict {
    /// No crossing in it.
    Clear,
    /// One crossing, of this incidence.
    One(Sign),
    /// One-to-one, its boundary within the band of the line.
    Near,
    /// Not decided.
    Open,
    /// A weight not shown positive.
    Unhulled,
}

/// What a near cell grown about its crossing reads ([`Walk::grown`]).
enum Grown<T> {
    /// One crossing in the grown region, which claims it.
    One(Region<T>, Sign),
    /// None in the grown region, so none in the near cell.
    Clear,
    /// A weight not shown positive.
    Unhulled,
    /// Nothing read.
    Open,
}

/// The walk over the chart's regions ([`read_on`]).
struct Walk<T: Real> {
    frame: Frame<T>,
    span: (T, T),
    pu: usize,
    pv: usize,
    band: Band,
    /// The cut's cells, which a grown region is restricted from.
    cut: Vec<Cell<T>>,
    /// The chart's domain, `[u0, u1, v0, v1]`, which a region is grown
    /// inside.
    domain: [f64; 4],
}

impl<T: Decide> Walk<T> {
    /// The region over `rect`: every cell of the cut it meets with area,
    /// restricted to their overlap.
    fn region(&self, rect: [f64; 4]) -> Region<T> {
        let parts = self
            .cut
            .iter()
            .filter_map(|cell| {
                overlap(rect, cell.rect).map(|part| cell.restricted(self.pu, self.pv, part))
            })
            .collect();
        Region { rect, parts }
    }

    /// The region's control points, every part's.
    fn points<'a>(&self, region: &'a Region<T>) -> impl Iterator<Item = Vec3<T>> + 'a {
        region.parts.iter().flat_map(|p| points(&p.net))
    }

    /// **The region's verdict** (module docs), with the first decision in
    /// the gap of a residual.
    ///
    /// `reach` asks the span's ends as well: a region wholly behind the
    /// start or past the end is clear of the span, though the line may
    /// cross it. `known` is the incidence of a region already shown
    /// one-to-one that holds this one, which is one-to-one with it: its
    /// cone test is not read again.
    fn verdict(
        &self,
        region: &Region<T>,
        reach: bool,
        known: Option<Sign>,
        pending: &mut Pending,
    ) -> Verdict {
        self.verdict_as(Read::Past(self.band), region, reach, known, pending)
    }

    /// [`Self::verdict`], each side read as `read` says.
    fn verdict_as(
        &self,
        read: Read,
        region: &Region<T>,
        reach: bool,
        known: Option<Sign>,
        pending: &mut Pending,
    ) -> Verdict {
        if !region
            .parts
            .iter()
            .flat_map(|p| &p.net)
            .all(|h| h[3].structure_positive())
        {
            return Verdict::Unhulled;
        }
        let Frame { d, n1, n2 } = self.frame;
        // A crossing is closed on by the frame's planes alone, which are the
        // same at every halving ([`Self::own_across`]).
        let own = matches!(read, Read::Past(_)).then(|| self.own_across(region));
        for n in [n1, n2].into_iter().chain(own.into_iter().flatten()) {
            if one_side_as(
                SplineFaceRead::PastTheBand,
                LinePatchRead::NarrowClear,
                self.points(region).map(|x| x.dot(n)),
                read,
                &mut pending.sides,
            )
            .is_some()
            {
                return Verdict::Clear;
            }
        }
        if reach {
            let (t0, t1) = self.span;
            let (lo, hi) = (t0.min(t1), t0.max(t1));
            // The span's ends are read past the band alone.
            let band = Read::Past(self.band);
            let behind = one_side_as(
                SplineFaceRead::PastTheEnd,
                SplineFaceRead::PastTheEnd,
                self.points(region).map(|x| x.dot(d) - lo),
                band,
                &mut pending.sides,
            );
            let past = one_side_as(
                SplineFaceRead::PastTheEnd,
                SplineFaceRead::PastTheEnd,
                self.points(region).map(|x| x.dot(d) - hi),
                band,
                &mut pending.sides,
            );
            if behind == Some(Sign::Negative) || past == Some(Sign::Positive) {
                return Verdict::Clear;
            }
        }
        let Some(incidence) = known.or_else(|| self.one_to_one(region, &mut pending.route)) else {
            return Verdict::Open;
        };
        match boundary_parity(self, region, read, &mut pending.route) {
            Some(true) => Verdict::One(incidence),
            Some(false) => Verdict::Clear,
            None => Verdict::Near,
        }
    }

    /// **The region's own two planes through the line**: their unit
    /// normals, the first the way that the region's points spread least
    /// about, seen along the line. A region that the line runs along is
    /// thin that way, and in no other, so it is read clear at the size where
    /// it is flat to the band. The directions are
    /// places: a turn of the frame about the line, by any angle. Any unit
    /// `n` square to the line reads soundly: a point's distance from the
    /// line is at least `|n·(S − q)|`, so a hull past the band along `n` is
    /// past it from the line. The two are the frame's own turned, unit and
    /// square to the line to the rounding that those are.
    ///
    /// They read a region clear and never within the band: a region that
    /// the line's own two planes do not hold may have a part, or a growth
    /// of one, that reads the crossing. And they are asked while a crossing
    /// is looked for and not while it is closed on ([`Read::Proved`]):
    /// planes that turn with a region of a few scalars' width close on a
    /// wider bracket more often, and a reader of each scalar in a bracket
    /// takes few of them (`cross`'s `EACH_SCALARS`).
    fn own_across(&self, region: &Region<T>) -> impl Iterator<Item = Vec3<T>> + use<T> {
        let Frame { n1, n2, .. } = self.frame;
        let seen: Vec<[f64; 2]> = self
            .points(region)
            .map(|x| [n1, n2].map(|n| x.dot(n).middle().unwrap_or(f64::NAN)))
            .collect();
        let count = seen.iter().fold(0.0, |n, _| n + 1.0);
        let mean = [0, 1].map(|k| seen.iter().map(|p| p[k]).sum::<f64>() / count);
        let spread = |i: usize, j: usize| -> f64 {
            seen.iter()
                .map(|p| (p[i] - mean[i]) * (p[j] - mean[j]))
                .sum()
        };
        // Twice the angle that they spread most along is that of
        // `(x, y)`, and half an angle's direction is the sum of its own
        // and the axis', taken off the axis that it is nearer.
        let (x, y) = (spread(0, 0) - spread(1, 1), 2.0 * spread(0, 1));
        let r = (x.powi(2) + y.powi(2)).sqrt();
        let (c, s) = if x >= 0.0 { (r + x, y) } else { (y, r - x) };
        let own = (r > 0.0 && r.is_finite()).then(|| {
            let (c, s) = (T::from_place(c), T::from_place(s));
            let size = (c.powi(2) + s.powi(2)).sqrt();
            let (c, s) = (c / size, s / size);
            [n2 * c - n1 * s, n1 * c + n2 * s]
        });
        own.into_iter().flatten()
    }

    /// Whether no coefficient of one residual over the region is shown past
    /// the band (module docs, *Within the band*). The region is then
    /// refused, and rests on the undecided ones of that residual.
    fn within(&self, region: &Region<T>, pending: &mut Pending) -> bool {
        let Frame { n1, n2, .. } = self.frame;
        for n in [n1, n2] {
            // A coefficient past the band says only that this residual does
            // not hold the region: the next is read, or the region is cut.
            let held = search_step(SplineFaceRead::PastTheBand, || {
                let mut wanting = Wanting::default();
                let past = self.points(region).any(|x| {
                    let at = one_sided(
                        SplineFaceRead::PastTheBand,
                        Margin::of(x.dot(n)),
                        self.band,
                        "a proof: a region with no coefficient shown past the band is refused on it",
                    );
                    wanting.note(&at);
                    at.prunes(SizedPass::NonZero).is_some()
                });
                (!past).then_some(wanting)
            });
            if let Some(wanting) = held {
                pending.sides = pending.sides.then(wanting);
                return true;
            }
        }
        false
    }

    /// The incidence of a region shown one-to-one by either test (module
    /// docs): the cone test, which asks less of a region whose partials
    /// change length, or the turning test, which asks less of one whose
    /// partials turn together.
    fn one_to_one(&self, region: &Region<T>, wanting: &mut Wanting) -> Option<Sign> {
        let Frame { n1, n2, .. } = self.frame;
        let parts: Vec<Gradients<T>> = region
            .parts
            .iter()
            .map(|part| self.gradients(part, [n1, n2]))
            .collect();
        Self::cones_apart(&parts, wanting).or_else(|| Self::turn_together(&parts, wanting))
    }

    /// The boxes of four numbers read off every part's forms.
    fn boxes<const N: usize>(
        parts: &[Gradients<T>],
        of: impl Fn(&Gradients<T>) -> [Vec<T>; N],
    ) -> Option<[(T, T); N]> {
        let mut boxes: [Option<(T, T)>; N] = [None; N];
        for forms in parts {
            for (b, values) in boxes.iter_mut().zip(of(forms)) {
                *b = Some(joined(*b, hull(values.into_iter())?));
            }
        }
        let read: Vec<(T, T)> = boxes.into_iter().collect::<Option<_>>()?;
        read.try_into().ok()
    }

    /// **The cone test** (module docs): the sign of the corner
    /// determinants of the gradient boxes met over every part, where every
    /// one is proved that sign.
    fn cones_apart(parts: &[Gradients<T>], wanting: &mut Wanting) -> Option<Sign> {
        let [a_u, a_v, b_u, b_v] = Self::boxes(parts, |f| f.each_ref().map(|f| f.c.clone()))?;
        let mut sign = None;
        for au in [a_u.0, a_u.1] {
            for av in [a_v.0, a_v.1] {
                for bu in [b_u.0, b_u.1] {
                    for bv in [b_v.0, b_v.1] {
                        let det = au * bv - av * bu;
                        let side = prove_one_sided(LinePatchRead::Cone, Margin::sign_of(det), CUT);
                        wanting.note(&side);
                        match side.prunes(SizedPass::NonZero) {
                            Some(s) if sign.is_none_or(|k| k == s) => {
                                sign = Some(s);
                            }
                            _ => return None,
                        }
                    }
                }
            }
        }
        sign
    }

    /// **The turning test** (module docs): the sign of `det B`, where `J·B`
    /// is shown definite over every part: `J` the matrix of the two gradients
    /// and `B` any fixed one that turns the residuals' plane onto the chart's.
    ///
    /// Why that is one-to-one: a region is a rectangle, so the chord `e`
    /// of two of its points lies in it. `J` is enclosed over all of it, the
    /// hulls being met over every part, and `B` is one matrix for the whole
    /// of it, with `det B` proved off zero, so `e = B·x` for some `x ≠ 0`.
    /// Along the chord `x·(J·B)·x` keeps one sign and is never zero, and it
    /// is the rate of `x·(r₁, r₂)`, so the two ends have not one image. And
    /// `det J` has the sign of `det B`, a definite matrix's determinant being
    /// positive. Only
    /// the symmetric part of `J·B` is in `x·(J·B)·x`, and it is definite
    /// where its entries `a`, `b` on the diagonal are of one sign and the
    /// other's square is less than `a·b`.
    fn turn_together(parts: &[Gradients<T>], wanting: &mut Wanting) -> Option<Sign> {
        let middle = |k: usize| {
            let all = parts.iter().flat_map(|f| &f[k].c);
            let (n, sum) = all.fold((0.0, 0.0), |(n, sum), x| {
                (n + 1.0, sum + x.middle().unwrap_or(f64::NAN))
            });
            sum / n
        };
        // `B`: the adjugate of the middle over the size of its
        // determinant, so that `J·B` is near the identity or its negative.
        // Any numbers are as sound.
        let [a, b, c, d] = [0, 1, 2, 3].map(middle);
        let size = (a * d - b * c).abs();
        let back = [d / size, -b / size, -c / size, a / size];
        if !back.iter().all(|x| x.is_finite()) {
            return None;
        }
        let [p, q, r, s] = back.map(|x| T::from_place(x));
        // A proof's inequality, one-sided: a sign shown, or nothing.
        let mut shown = |x: T| {
            let side = prove_one_sided(LinePatchRead::Turning, Margin::sign_of(x), CUT);
            wanting.note(&side);
            side.prunes(SizedPass::NonZero)
        };
        let sign = shown(p * s - q * r)?;
        // The symmetric part of `J·B`, twice its last entry, on
        // coefficients of one degree: read entry by entry, what the two
        // partials turn by alike cancels in the last.
        let [xx, yy, xy] = Self::boxes(parts, |[a, b, c, d]| {
            let (a, b) = (a.elevated(true).c, b.elevated(false).c);
            let (c, d) = (c.elevated(true).c, d.elevated(false).c);
            let each = |f: &dyn Fn(usize) -> T| (0..a.len()).map(f).collect::<Vec<T>>();
            [
                each(&|k| a[k] * p + b[k] * r),
                each(&|k| c[k] * q + d[k] * s),
                each(&|k| a[k] * q + b[k] * s + c[k] * p + d[k] * r),
            ]
        })?;
        // Definite where the first two entries are of one sign and the
        // square of the last is less than the product of what they are at
        // least.
        let (one, least) = match shown(xx.0)? {
            Sign::Positive => (Sign::Positive, (xx.0, yy.0)),
            Sign::Negative | Sign::Zero => (Sign::Negative, (xx.1, yy.1)),
        };
        let room = |x: T| T::integer(4) * (least.0 * least.1) - x.powi(2);
        let definite = shown(least.0)? == one
            && shown(least.1)? == one
            && shown(room(xy.0))? == Sign::Positive
            && shown(room(xy.1))? == Sign::Positive;
        definite.then_some(sign)
    }

    /// One cell's quotient-rule numerators, `w²·∂rᵢ` along `u` and `v`,
    /// for `n₁` then `n₂`: `[n₁ u, n₁ v, n₂ u, n₂ v]`. A part's
    /// derivatives are over its own unit parameters, so each is scaled by
    /// the part's rectangle into the chart's parameters, the one scale
    /// every part's gradients are read at.
    fn gradients(&self, cell: &Cell<T>, normals: [Vec3<T>; 2]) -> Gradients<T> {
        let (pu, pv) = (self.pu, self.pv);
        // Weights scaled to at most one, so each numerator is at most the
        // gradient over the cell.
        let top = cell
            .net
            .iter()
            .map(|h| h[3])
            .fold(T::zero(), |m, w| m.max(w));
        let form = |f: &dyn Fn(&[T; 4]) -> T| Form {
            du: pu,
            dv: pv,
            c: cell.net.iter().map(|h| f(h) / top).collect(),
        };
        let w = form(&|h| h[3]);
        let [u0, u1, v0, v1] = cell.rect;
        let width = [cut_width::<T>(u0, u1), cut_width::<T>(v0, v1)];
        let of = |n: Vec3<T>, along_u: bool| {
            let r = form(&|h| n.x * h[0] + n.y * h[1] + n.z * h[2]);
            let mut g = w
                .times(&r.derivative(along_u))
                .less(&r.times(&w.derivative(along_u)));
            for c in &mut g.c {
                *c = *c / width[usize::from(!along_u)];
            }
            g
        };
        let [n1, n2] = normals;
        [of(n1, true), of(n1, false), of(n2, true), of(n2, false)]
    }

    /// The along-line coefficients' least and greatest, over every part.
    fn advance(&self, region: &Region<T>) -> (T, T) {
        let d = self.frame.d;
        hull(self.points(region).map(|x| x.dot(d))).unwrap_or_else(|| {
            let nan = T::from_f64(f64::NAN);
            (nan, nan)
        })
    }

    /// A cell's extent: the diagonal of its control points' box, on their
    /// brackets' middles (a place, deciding nothing); NaN where one is no
    /// finite number.
    fn extent(cell: &Cell<T>) -> f64 {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for x in points(&cell.net) {
            for (k, c) in [x.x, x.y, x.z].into_iter().enumerate() {
                let Some(c) = c.middle().filter(|c| c.is_finite()) else {
                    return f64::NAN;
                };
                lo[k] = lo[k].min(c);
                hi[k] = hi[k].max(c);
            }
        }
        (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt()
    }

    /// Whether an undecided cell is halved along `u`: across its longer way,
    /// unless it hardly moves across the line along that ([`halve_along_u`]).
    /// How far it moves across the line is how far the two residuals vary
    /// together: both are metres, along unit normals square to the line and to
    /// each other, and against one band. So where one varies along `u` and the
    /// other along `v`, the cell is halved each way in turn.
    fn halved_along_u(&self, cell: &Cell<T>) -> bool {
        let d = self.frame.d;
        let d = [d.x, d.y, d.z].map(|c| c.middle().unwrap_or(0.0));
        let across = cell.ways(self.pu, self.pv, d);
        halve_along_u(across, cell.longer_along_u(self.pu, self.pv))
    }

    /// The cell cut at `fraction` across its longer way, or its shorter
    /// (`across`).
    fn halves(&self, cell: &Cell<T>, fraction: Fraction, across: bool) -> (Cell<T>, Cell<T>) {
        let longer = cell.longer_along_u(self.pu, self.pv);
        cell.split_at(self.pu, self.pv, longer != across, fraction)
    }

    /// **A near cell grown about its crossing** (module docs): its
    /// rectangle grown by half its size each way, inside the chart's
    /// domain and across the cut's knot lines, clear of every claim, and
    /// read again.
    fn grown(&self, cell: &Region<T>, claims: &[[f64; 4]], pending: &mut Pending) -> Grown<T> {
        let [u0, u1, v0, v1] = cell.rect;
        let (du, dv) = ((u1 - u0) / 2.0, (v1 - v0) / 2.0);
        let [a0, a1, b0, b1] = self.domain;
        let rect = [
            (u0 - du).max(a0),
            (u1 + du).min(a1),
            (v0 - dv).max(b0),
            (v1 + dv).min(b1),
        ];
        if rect == cell.rect || claims.iter().any(|c| overlap(rect, *c).is_some()) {
            return Grown::Open;
        }
        let grown = self.region(rect);
        match self.verdict(&grown, true, None, pending) {
            Verdict::One(incidence) => Grown::One(grown, incidence),
            Verdict::Clear => Grown::Clear,
            Verdict::Unhulled => Grown::Unhulled,
            Verdict::Near | Verdict::Open => Grown::Open,
        }
    }

    /// Whether the region over `rect` is shown to hold no crossing:
    /// decided clear, or one-to-one with a boundary that does not wind
    /// round the line.
    fn holds_none(&self, rect: [f64; 4], pending: &mut Pending) -> bool {
        matches!(
            self.verdict(&self.region(rect), false, None, pending),
            Verdict::Clear
        )
    }

    /// **A found crossing narrowed** (module docs): cut until its
    /// along-line coefficients' spread is not decided past the band,
    /// keeping the part that holds it, or until no part can be shown to;
    /// `Err` where two parts read as holding it, or none, which the
    /// region's one crossing contradicts.
    fn narrowed(
        &self,
        mut region: Region<T>,
        incidence: Sign,
        pending: &mut Pending,
    ) -> Result<Region<T>, Region<T>> {
        let read = Read::Past(self.band);
        loop {
            let (lo, hi) = self.advance(&region);
            let wide = one_sided(LinePatchRead::Narrow, Margin::of(hi - lo), self.band, HELD);
            pending.route.note(&wide);
            if wide.prunes(SizedPass::Positive).is_none() || region.depth() >= NARROW_DEPTH {
                return Ok(region);
            }
            let mut next = None;
            for parts in self.ways(&region) {
                // A part decided clear of the line (its span's ends not
                // asked: the crossing may lie past them), or shown to hold
                // none, leaves the crossing in the others.
                let reads = self.held(read, &parts, incidence, pending);
                let holding = reads.iter().filter(|r| **r == Some(true)).count();
                let clear = reads.iter().filter(|r| **r == Some(false)).count();
                if holding > 1 || clear == parts.len() {
                    return Err(region);
                }
                let pick = if holding == 1 {
                    reads.iter().position(|r| *r == Some(true))
                } else if clear + 1 == parts.len() {
                    reads.iter().position(Option::is_none)
                } else {
                    None
                };
                if let Some(k) = pick {
                    next = parts.into_iter().nth(k);
                    break;
                }
            }
            match next {
                Some(part) => region = part,
                None => return Ok(region),
            }
        }
    }

    /// **A narrowed crossing closed on** (module docs): its region cut
    /// on, each part's sides read by proved signs, keeping the part
    /// shown to hold the crossing while every other is shown clear of
    /// it, until the scalar no longer tells the region's ends apart along
    /// the line (`LinePatchRead::NarrowSpread`) or no cut reads so.
    /// The region it is handed holds the crossing, and each part kept
    /// does, so what is returned does: a cut that reads otherwise (two
    /// parts holding, or none) is one the scalar does not resolve, and
    /// is not taken. Why the closing stopped is handed back beside the
    /// region ([`Closing`]), and what it was not shown goes on `wanting`: a
    /// crossing that is found is the region's however far it closed, and
    /// one refused for its place rests on it.
    fn closed(
        &self,
        mut region: Region<T>,
        incidence: Sign,
        wanting: &mut Wanting,
    ) -> (Region<T>, Closing) {
        loop {
            let (lo, hi) = self.advance(&region);
            let apart =
                prove_one_sided(LinePatchRead::NarrowSpread, Margin::sign_of(hi - lo), HELD);
            wanting.note(&apart);
            if apart.prunes(SizedPass::Positive).is_none() {
                return (region, Closing::Spread);
            }
            if region.depth() >= CLOSE_DEPTH {
                return (region, Closing::Depth);
            }
            // What the cuts tried were not shown.
            let mut pending = Pending::default();
            let next = self.ways(&region).into_iter().find_map(|parts| {
                // A part with no area is one the chart's parameters do
                // not resolve.
                if parts
                    .iter()
                    .any(|p| !(p.rect[0] < p.rect[1] && p.rect[2] < p.rect[3]))
                {
                    return None;
                }
                let reads = self.held(Read::Proved, &parts, incidence, &mut pending);
                let holding = reads.iter().position(|r| *r == Some(true))?;
                let others_clear = reads
                    .iter()
                    .enumerate()
                    .all(|(k, r)| k == holding || *r == Some(false));
                others_clear
                    .then(|| parts.into_iter().nth(holding))
                    .flatten()
            });
            *wanting = wanting.then(pending.all());
            match next {
                Some(part) => region = part,
                None => return (region, Closing::Unread(pending.sides.undecided())),
            }
        }
    }

    /// Each of `parts` read as holding the one crossing of incidence
    /// `incidence` (`Some(true)`), as holding none (`Some(false)`), or
    /// not read.
    fn held(
        &self,
        read: Read,
        parts: &[Region<T>],
        incidence: Sign,
        pending: &mut Pending,
    ) -> Vec<Option<bool>> {
        parts
            .iter()
            .map(
                |part| match self.verdict_as(read, part, false, Some(incidence), pending) {
                    Verdict::One(_) => Some(true),
                    Verdict::Clear => Some(false),
                    _ => None,
                },
            )
            .collect()
    }

    /// The ways a found crossing's region is cut, in the order tried.
    fn ways(&self, region: &Region<T>) -> Vec<Vec<Region<T>>> {
        match region.parts.as_slice() {
            // One cell: halved, the other way, then off the halving's
            // grid, a crossing within the band of a cut leaving both
            // halves undecided.
            [cell] => CUTS
                .iter()
                .map(|&(fraction, across)| {
                    let (a, b) = self.halves(cell, fraction, across);
                    vec![Region::of(a), Region::of(b)]
                })
                .collect(),
            // A grown region across knot lines: its rectangle cut the
            // same ways, each side the region over it, then its
            // cells' parts.
            parts => {
                let longer = parts
                    .first()
                    .is_none_or(|p| p.longer_along_u(self.pu, self.pv));
                let mut ways: Vec<Vec<Region<T>>> = CUTS
                    .iter()
                    .map(|&(fraction, across)| {
                        let (a, b) = cut(region.rect, fraction, longer != across);
                        vec![self.region(a), self.region(b)]
                    })
                    .collect();
                ways.push(parts.iter().cloned().map(Region::of).collect());
                ways
            }
        }
    }
}

/// **The parity of the boundary's image about the origin** (module
/// docs): `Some` where every row of the region's boundary is read clear
/// of the ray or crossing it as its ends say, along one of the four axis
/// rays of the residuals' plane; `None` where none reads so. A part's
/// row lies on the boundary where its side is the region's.
fn boundary_parity<T: Decide>(
    walk: &Walk<T>,
    region: &Region<T>,
    read: Read,
    wanting: &mut Wanting,
) -> Option<bool> {
    let (pu, pv) = (walk.pu, walk.pv);
    let Frame { n1, n2, .. } = walk.frame;
    let mut rows: Vec<Vec<[T; 3]>> = Vec::new();
    for cell in &region.parts {
        let at = |i: usize, j: usize| {
            let h = cell.net[i * (pv + 1) + j];
            [
                n1.x * h[0] + n1.y * h[1] + n1.z * h[2],
                n2.x * h[0] + n2.y * h[1] + n2.z * h[2],
                h[3],
            ]
        };
        // The sides, `[u0, u1, v0, v1]`: the rows at `i = 0`, `i = pu`,
        // `j = 0`, `j = pv`. Parity is a count, so no row's direction
        // matters.
        #[allow(clippy::float_cmp)] // a part's side is the region's own value where it lies on it
        let on = |k: usize| cell.rect[k] == region.rect[k];
        if on(0) {
            rows.push((0..=pv).map(|j| at(0, j)).collect());
        }
        if on(1) {
            rows.push((0..=pv).map(|j| at(pu, j)).collect());
        }
        if on(2) {
            rows.push((0..=pu).map(|i| at(i, 0)).collect());
        }
        if on(3) {
            rows.push((0..=pu).map(|i| at(i, pv)).collect());
        }
    }
    // The ray along +x in each frame `(x, y)` of the plane.
    let frames: [fn([T; 3]) -> [T; 3]; 4] = [
        |[a, b, w]| [a, b, w],
        |[a, b, w]| [b, T::zero() - a, w],
        |[a, b, w]| [T::zero() - a, T::zero() - b, w],
        |[a, b, w]| [T::zero() - b, a, w],
    ];
    // A ray with a row it does not read is given up whole, the rows that it
    // did read with it, for the next.
    frames.into_iter().find_map(|turn| {
        search_step(LinePatchRead::Winding, || {
            let mut parity = false;
            for row in &rows {
                let row: Vec<[T; 3]> = row.iter().map(|&h| turn(h)).collect();
                parity ^= row_parity(&row, read, 0, wanting)?;
            }
            Some(parity)
        })
    })
}

/// How often a rational row `(x, y, w)` crosses the ray `y = 0, x > 0`,
/// mod 2; `None` where it is not read.
fn row_parity<T: Decide>(
    row: &[[T; 3]],
    read: Read,
    depth: usize,
    wanting: &mut Wanting,
) -> Option<bool> {
    let x = || row.iter().map(|h| h[0] / h[2]);
    let y = || row.iter().map(|h| h[1] / h[2]);
    // A decision in the gap is the cut's, not the line's: it is the route's
    // ([`Pending`]), and never the refusal itself.
    let mut side = |values: &mut dyn Iterator<Item = T>| {
        one_side_as(
            LinePatchRead::Winding,
            LinePatchRead::NarrowWinding,
            values,
            read,
            wanting,
        )
    };
    if side(&mut y()).is_some() || side(&mut x()) == Some(Sign::Negative) {
        return Some(false);
    }
    if side(&mut x()) == Some(Sign::Positive) {
        let mut end = |h: &[T; 3]| {
            let at = read.side_as(
                LinePatchRead::Winding,
                LinePatchRead::NarrowWinding,
                h[1] / h[2],
            );
            wanting.note(&at);
            at.prunes(SizedPass::NonZero)
        };
        if let (Some(first), Some(last)) = (row.first(), row.last()) {
            match (end(first), end(last)) {
                (
                    Some(a @ (Sign::Positive | Sign::Negative)),
                    Some(b @ (Sign::Positive | Sign::Negative)),
                ) => {
                    return Some(a != b);
                }
                _ => return None,
            }
        }
    }
    if depth >= ROW_DEPTH {
        return None;
    }
    // De Casteljau at the half, in homogeneous form.
    let n = row.len() - 1;
    let half = T::from_f64(0.5);
    let mut work = row.to_vec();
    let (mut left, mut right) = (Vec::with_capacity(n + 1), Vec::with_capacity(n + 1));
    for level in 0..=n {
        left.push(work[0]);
        right.push(work[n - level]);
        for i in 0..n - level {
            work[i] = core::array::from_fn(|c| work[i][c] + (work[i + 1][c] - work[i][c]) * half);
        }
    }
    right.reverse();
    let a = row_parity(&left, read, depth + 1, wanting)?;
    let b = row_parity(&right, read, depth + 1, wanting)?;
    Some(a ^ b)
}

/// **Why a found crossing's closing stopped** (the walk's `closed`).
#[derive(Clone, Copy, Debug)]
pub enum Closing {
    /// The scalar no longer tells the region's two ends apart along the
    /// line: the bracket is as short as the scalar states one.
    Spread,
    /// The closing's last halving ([`CLOSE_DEPTH`]), with the ends still
    /// apart: the bracket keeps the length it came to.
    Depth,
    /// No cut of the region read one part holding the crossing and
    /// every other clear, with the first decision in the gap among them
    /// where one fell there: the bracket keeps the region's length. The
    /// reading is told here and is on no record: a found crossing does not
    /// rest on how short its bracket is, and one refused for its place
    /// leaves the closing's readings itself.
    Unread(Option<Indeterminate>),
}

/// **What one reading cost** ([`read_measured`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct Measure {
    /// Cells visited.
    pub visits: usize,
    /// The deepest cell visited, narrowed to, or closed on: a found
    /// crossing's closing (the walk's `closed`) goes on from the depth its
    /// narrowing stopped at, so a reading that finds a crossing reads
    /// the closing's depth here.
    pub depth: usize,
    /// Why the last found crossing's closing stopped, and how many
    /// closings stopped short of the scalar's spread
    /// ([`Closing::Depth`], [`Closing::Unread`]).
    pub closing: Option<Closing>,
    /// Closings that stopped short of the scalar's spread.
    pub unclosed: usize,
    /// Near cells grown.
    pub grown: usize,
    /// Overlaps with a claim read before a crossing was counted.
    pub overlaps: usize,
}

/// **The line's crossings of `chart` over the line's parameters `span`**
/// (module docs), in no order, read over every cell of the chart: the
/// table's placement orders them. What it cost is counted into `measure`.
///
/// It says nothing to a screw's guard; a face's line is read by
/// [`read_on`].
///
/// # Errors
///
/// [`PatchRefusal`]: the stretches not read, with the crossings found, or
/// the whole reading.
pub fn read_measured<T: Decide>(
    line: &geom::Line<T>,
    span: (T, T),
    chart: &NurbsSurface<T>,
    band: Band,
    measure: &mut Measure,
) -> Result<Vec<PatchCrossing<T>>, PatchRefusal<T>> {
    let Some(Cut { cells, pu, pv }) = Cut::<T>::of(chart, about(line)) else {
        return Err(uncut());
    };
    let start = cells.clone();
    walk(
        line,
        span,
        Cells {
            start,
            cut: cells,
            degrees: (pu, pv),
        },
        chart,
        band,
        measure,
    )
}

/// **The line's crossings of `surface`'s chart over `span`, by what is
/// known of it**: a screw's wall is read over the parts of it that its flat
/// section leaves within the band of the line
/// ([`geom::surfaces::screw_fit::ScrewNet::near_line`]), each the stored
/// net's own cell read as any other is. Every other part is proved further
/// than the band from the line over the span, so it holds no crossing. The
/// walk of every cell ([`read_measured`]) may call a region there a stretch
/// before it is shown clear, so the section may answer where that walk
/// refuses. Any other chart is walked whole, and so is a wall whose section
/// does not answer, which is reported.
///
/// # Errors
///
/// As [`read_measured`]'s, and a surface with no spline chart.
pub fn read_on<T: Decide>(
    line: &geom::Line<T>,
    span: (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Vec<PatchCrossing<T>>, PatchRefusal<T>> {
    read_on_measured(line, span, surface, band, &mut Measure::default())
}

/// [`read_on`], counting what it cost into `measure`.
///
/// # Errors
///
/// As [`read_on`]'s.
pub fn read_on_measured<T: Decide>(
    line: &geom::Line<T>,
    span: (T, T),
    surface: &geom::Surface<T>,
    band: Band,
    measure: &mut Measure,
) -> Result<Vec<PatchCrossing<T>>, PatchRefusal<T>> {
    let Some(chart) = surface.spline_chart() else {
        return Err(PatchRefusal::Whole(MeetFault::Desync));
    };
    let near = near_parts(line, span, surface, band);
    read_about(line, span, (surface, chart), near.as_deref(), band, measure)
}

/// The line's crossings of `surface`'s `chart` in its parts `near`, or in
/// every cell, which is reported of a screw's wall: where the section named
/// no parts, or a part that it named is not cut.
fn read_about<T: Decide>(
    line: &geom::Line<T>,
    span: (T, T),
    (surface, chart): (&geom::Surface<T>, &NurbsSurface<T>),
    near: Option<&[(usize, usize)]>,
    band: Band,
    measure: &mut Measure,
) -> Result<Vec<PatchCrossing<T>>, PatchRefusal<T>> {
    let cells = near.and_then(|near| Cells::about_parts(chart, about(line), near));
    if let Some(cells) = cells {
        return walk(line, span, cells, chart, band, measure);
    }
    geom::surfaces::screw::screw_took_general_route(surface, "a line across a face");
    read_measured(line, span, chart, band, measure)
}

/// The parts of a screw's wall that may lie within the band of the line
/// over `span`; `None` on any other surface, and where the section does
/// not say.
fn near_parts<T: Decide>(
    line: &geom::Line<T>,
    span: (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Option<Vec<(usize, usize)>> {
    let net = surface.approx()?.screw_net()?;
    let read = |x: T| x.structure_ends().map(Interval::from);
    let (o, d) = (line.origin, line.dir.get());
    let origin = Point3::new(read(o.x)?, read(o.y)?, read(o.z)?);
    let dir = Vec3::new(read(d.x)?, read(d.y)?, read(d.z)?);
    let (a, b) = (span.0.structure_ends()?, span.1.structure_ends()?);
    // A point whose foot lies past an end by more than the band is clear
    // of the span. Twice it leaves room for a direction that is unit to
    // rounding.
    let within = band.escalate();
    let over = (
        a.lo().min(b.lo()) - 2.0 * within,
        a.hi().max(b.hi()) + 2.0 * within,
    );
    net.near_line((origin, dir), over, within)
}

/// The point that a chart's cells are held about.
fn about<T: Real>(line: &geom::Line<T>) -> Vec3<T> {
    line.origin - Point3::origin()
}

/// The refusal of a chart that does not cut.
fn uncut<T>() -> PatchRefusal<T> {
    PatchRefusal::Whole(MeetFault::Unsupported {
        pose: "a spline chart that does not cut to Bézier cells",
    })
}

/// **What a walk reads**: the cells that it starts from, and the cut that
/// a region grown about a crossing is restricted from, which holds every
/// cell beside one of those.
struct Cells<T> {
    start: Vec<Cell<T>>,
    cut: Vec<Cell<T>>,
    degrees: (usize, usize),
}

impl<T: Decide> Cells<T> {
    /// The cells of `parts`, each its place along `u` and along `v`, and
    /// those beside them: a cell is grown by half its size each way, on
    /// even knots within the cells next to it. `None` where one does not cut,
    /// or the chart has not every one of `parts`: a part passed over could
    /// hold a crossing.
    fn about_parts(
        chart: &NurbsSurface<T>,
        centre: Vec3<T>,
        parts: &[(usize, usize)],
    ) -> Option<Self> {
        let (ku, kv) = (chart.knot_values_u(), chart.knot_values_v());
        let (nu, nv) = (ku.runs().count() - 1, kv.runs().count() - 1);
        let beside = |k: usize, n: usize| k.saturating_sub(1)..(k + 2).min(n);
        let with: std::collections::BTreeSet<(usize, usize)> = parts
            .iter()
            .flat_map(|&(i, j)| beside(i, nu).flat_map(move |a| beside(j, nv).map(move |b| (a, b))))
            .collect();
        let mut start = Vec::with_capacity(parts.len());
        let mut cut = Vec::with_capacity(with.len());
        for part in with {
            let cell = Cell::of_chart(chart, centre, part)?;
            if parts.binary_search(&part).is_ok() {
                start.push(cell.clone());
            }
            cut.push(cell);
        }
        (start.len() == parts.len()).then_some(Self {
            start,
            cut,
            degrees: (ku.degree(), kv.degree()),
        })
    }
}

/// The walk of a line over `cells` of `chart`.
fn walk<T: Decide>(
    line: &geom::Line<T>,
    span: (T, T),
    cells: Cells<T>,
    chart: &NurbsSurface<T>,
    band: Band,
    measure: &mut Measure,
) -> Result<Vec<PatchCrossing<T>>, PatchRefusal<T>> {
    let Cells {
        start,
        cut,
        degrees: (pu, pv),
    } = cells;
    let (Some(ku), Some(kv)) = (
        chart.knot_values_u().breakpoint_values(),
        chart.knot_values_v().breakpoint_values(),
    ) else {
        return Err(uncut());
    };
    let walk = Walk {
        frame: Frame::of(line),
        span,
        pu,
        pv,
        band,
        cut,
        domain: [ku[0], ku[ku.len() - 1], kv[0], kv[kv.len() - 1]],
    };
    // Each cell beside what its ancestors were cut for want of.
    let mut stack: Vec<(Cell<T>, Wanting)> = start
        .into_iter()
        .rev()
        .map(|cell| (cell, Wanting::default()))
        .collect();
    // The same of every cell cut, which a walk that runs out rests on.
    let mut cut_for = Wanting::default();
    let mut claims: Vec<[f64; 4]> = Vec::new();
    let (mut found, mut unread) = (Vec::new(), Vec::new());
    let mut visits = 0usize;
    let search = geom_core::work::Search::open();
    while let Some((cell, before)) = stack.pop() {
        search.round();
        visits += 1;
        measure.visits += 1;
        measure.depth = measure.depth.max(cell.depth);
        if visits > CELL_VISITS {
            if cut_for.rests().is_none() {
                rests_on_the_last(LinePatchRead::Winding);
            }
            return Err(PatchRefusal::Whole(MeetFault::Unsettled(Unsettled::Spent(
                Allowed::fixed(VISITS_CAP).ran_out(CELL_VISITS),
            ))));
        }
        // A cell inside a claim holds no crossing but its claim's.
        if claims.iter().any(|c| inside(cell.rect, *c)) {
            continue;
        }
        let mut pending = Pending {
            before,
            ..Pending::default()
        };
        let region = Region::of(cell);
        let (region, incidence) = match walk.verdict(&region, true, None, &mut pending) {
            Verdict::Clear => continue,
            Verdict::Unhulled => return Err(unhulled(pending)),
            Verdict::One(incidence) => (region, incidence),
            Verdict::Near => {
                measure.grown += 1;
                match walk.grown(&region, &claims, &mut pending) {
                    Grown::One(grown, incidence) => (grown, incidence),
                    Grown::Clear => continue,
                    Grown::Unhulled => return Err(unhulled(pending)),
                    Grown::Open => {
                        cut_for = cut_for.then(pending.all());
                        // question-mark: not-a-search — its one refusal is a net with no number in it, whole at any cell.
                        undecided(&walk, &mut stack, &mut unread, region, pending)?;
                        continue;
                    }
                }
            }
            Verdict::Open => {
                cut_for = cut_for.then(pending.all());
                // question-mark: not-a-search — its one refusal is a net with no number in it, whole at any cell.
                undecided(&walk, &mut stack, &mut unread, region, pending)?;
                continue;
            }
        };
        // The crossing is this region's alone, and no claim's: where the
        // two overlap, the overlap is shown to hold none.
        let overlaps: Vec<[f64; 4]> = claims
            .iter()
            .filter_map(|c| overlap(region.rect, *c))
            .collect();
        measure.overlaps += overlaps.len();
        if !overlaps
            .into_iter()
            .all(|o| walk.holds_none(o, &mut pending))
        {
            unread.push(stretch(&walk, &region, pending, Unsettled::Tangency));
            continue;
        }
        claims.push(region.rect);
        let narrow = match walk.narrowed(region, incidence, &mut pending) {
            Ok(narrow) => narrow,
            Err(region) => {
                unread.push(stretch(&walk, &region, pending, Unsettled::Tangency));
                continue;
            }
        };
        // The chart rectangle a reader places against the face's trim is
        // the cell the walk read one crossing in; the closing narrows what
        // bounds the crossing along the line.
        let cell = narrow.rect;
        let (narrow, closing) = walk.closed(narrow, incidence, &mut pending.route);
        measure.depth = measure.depth.max(narrow.depth());
        measure.closing = Some(closing);
        measure.unclosed += usize::from(!matches!(closing, Closing::Spread));
        let advance = walk.advance(&narrow);
        // Inside the span past the band, or wholly outside it; else in
        // band of an end, a stretch. Read on the closed advance: what
        // stands within the band of an end is the crossing, not the cell
        // the walk found it in.
        let (t0, t1) = span;
        let (s0, s1) = (t0.min(t1), t0.max(t1));
        let reach = |x: T| decide(SplineFaceRead::PastTheEnd, Margin::of(x), band);
        match (reach(advance.0 - s0), reach(advance.1 - s1)) {
            (Ok(Sign::Positive), Ok(Sign::Negative)) => found.push(PatchCrossing {
                advance: Advance {
                    lo: advance.0,
                    hi: advance.1,
                },
                rect: cell,
                incidence,
            }),
            _ if matches!(reach(advance.1 - s0), Ok(Sign::Negative))
                || matches!(reach(advance.0 - s1), Ok(Sign::Positive)) => {}
            (a, b) => {
                let fault = a.err().or(b.err()).map(Escalation::erased);
                unread.push(match fault {
                    Some(diag) => Unread {
                        window: walk.advance(&narrow),
                        fault: MeetFault::Escalated(diag),
                    },
                    None => stretch(&walk, &narrow, pending, Unsettled::Tangency),
                });
            }
        }
    }
    if unread.is_empty() {
        Ok(found)
    } else {
        Err(PatchRefusal::Stretches { found, unread })
    }
}

/// The refusal of a cell whose weights are not shown positive, which rests
/// on what the walk was not shown before it, if anything. The weights'
/// own test is structure and no decision, so it has no reading to leave.
fn unhulled<T>(pending: Pending) -> PatchRefusal<T> {
    let _ = pending.all().rests();
    PatchRefusal::Whole(MeetFault::Unsupported {
        pose: "a spline chart cell whose weights are not shown positive",
    })
}

/// **Why a cell is cut no further**, or `None` where it is halved: the
/// floor, asked first, where it is not `wide` (no wider than half the band's
/// zero), then the halvings it may make ([`CELL_DEPTH`]).
fn stopped(wide: bool, depth: usize) -> Option<Unsettled> {
    if !wide {
        return Some(Unsettled::Floor);
    }
    (depth >= CELL_DEPTH).then(|| Unsettled::Spent(Allowed::fixed(DEPTH_CAP).ran_out(depth)))
}

/// An undecided cell (module docs): within the band, a stretch; cut no
/// further ([`stopped`]), a stretch; else halved onto the stack.
///
/// # Errors
///
/// The whole patch's, where the cell has a control point that is no finite
/// number.
fn undecided<T: Decide>(
    walk: &Walk<T>,
    stack: &mut Vec<(Cell<T>, Wanting)>,
    unread: &mut Vec<Unread<T>>,
    region: Region<T>,
    mut pending: Pending,
) -> Result<(), PatchRefusal<T>> {
    if walk.within(&region, &mut pending) {
        if pending.sides.undecided().is_none() {
            // One residual is decided within the zero all over the region,
            // so at every member no boundary of it, nor of its growth to
            // twice its size, winds past the escalation: its own cone and
            // winding could have shown nothing.
            pending.route = Wanting::default();
        }
        unread.push(stretch(walk, &region, pending, Unsettled::Tangency));
        return Ok(());
    }
    let Some(cell) = region.parts.into_iter().next() else {
        return Ok(());
    };
    let floor = Walk::<T>::extent(&cell);
    if floor.is_nan() {
        // No carrier to read a part of: the whole patch, whatever stretches
        // it had.
        let _ = pending.all().rests();
        return Err(PatchRefusal::Whole(MeetFault::Unsupported {
            pose: "a spline chart with a control point that is no finite number",
        }));
    }
    let wide = floor >= 0.5 * walk.band.zero();
    if let Some(why) = stopped(wide, cell.depth) {
        if pending.all().undecided().is_none() {
            // Its boundary has decided sides on both hands.
            rests_on_the_last(LinePatchRead::Winding);
        }
        unread.push(stretch(walk, &Region::of(cell), pending, why));
        return Ok(());
    }
    let along_u = walk.halved_along_u(&cell);
    let (a, b) = cell.split_at(walk.pu, walk.pv, along_u, Fraction::Half);
    let before = pending.all();
    stack.push((b, before));
    stack.push((a, before));
    Ok(())
}

/// A rectangle's width between two cuts, which are places: what brings the
/// derivatives over a part's own unit parameters to the chart's
/// ([`Walk::gradients`]). Both one-to-one tests join the parts' boxes, so
/// their widths against each other can set its sign. The scaled boxes hold
/// the chart's gradients wherever the cuts were put, so the verdict is as
/// sound at any.
fn cut_width<T: Real>(lo: f64, hi: f64) -> T {
    T::from_place(hi) - T::from_place(lo)
}

/// The rectangle cut at `fraction` along `u` (`along_u`) or `v`: the
/// cut's place, deciding nothing.
fn cut(rect: [f64; 4], fraction: Fraction, along_u: bool) -> ([f64; 4], [f64; 4]) {
    let f = match fraction {
        Fraction::Half => 0.5,
        Fraction::ThreeEighths => 0.375,
        Fraction::At(f) => f,
    };
    let k = if along_u { 0 } else { 2 };
    let at = rect[k] + f * (rect[k + 1] - rect[k]);
    let (mut a, mut b) = (rect, rect);
    a[k + 1] = at;
    b[k] = at;
    (a, b)
}

/// Whether rectangle `a` lies inside `b`.
fn inside(a: [f64; 4], b: [f64; 4]) -> bool {
    b[0] <= a[0] && a[1] <= b[1] && b[2] <= a[2] && a[3] <= b[3]
}

/// The overlap of two rectangles, where it has area.
fn overlap(a: [f64; 4], b: [f64; 4]) -> Option<[f64; 4]> {
    let o = [
        a[0].max(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].min(b[3]),
    ];
    (o[0] < o[1] && o[2] < o[3]).then_some(o)
}

/// An unread region's stretch, and what it rests on, on the record: its
/// diagnostics where one of its sides fell in the gap, else the limit `why`.
/// A cap is told only of a region with no side there: one with a side in the
/// gap may be undecided at any size.
/// What sent the walk here ([`Pending::before`], [`Pending::route`]) goes
/// with either where a narrower box may decide it, so a stretch that leaves
/// nothing undecided is one at every member.
///
/// The window is the region's whole reach along the line, not a band
/// about an end, so a reader may not take it as one: `topo`'s region
/// landing reader, which skips an `Escalated` window off a leg by its
/// centre, crosses an edge with a plane alone and never reaches this
/// arm. It has no width where the region is met at one parameter, and it
/// is not widened. Point containment passes over a window whose stretch of
/// the ray it proves far from the face, and refuses the ray on any other
/// (`topo::solid_contain`'s `spline_crossings`), so where the window
/// stands is part of the answer.
fn stretch<T: Decide>(
    walk: &Walk<T>,
    region: &Region<T>,
    pending: Pending,
    why: Unsettled,
) -> Unread<T> {
    let sides = pending.sides;
    let sent = pending.before.then(pending.route);
    let sent = if sent.may_settle() {
        sent
    } else {
        sent.rests_in_samples();
        Wanting::default()
    };
    let sided = sides.undecided().is_some();
    // The region's own side speaks: it is what the refusal is.
    let undecided = sides.then(sent).rests().filter(|_| sided);
    Unread {
        window: walk.advance(region),
        fault: undecided.map_or(MeetFault::Unsettled(why), MeetFault::Escalated),
    }
}

/// The point of the line at parameter `t`.
#[must_use]
pub fn point_at<T: Real>(line: &geom::Line<T>, t: T) -> Point3<T> {
    line.origin + line.dir.get() * t
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod region_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::*;
    use core::num::NonZeroUsize;
    use geom_core::UnitVec3;
    use geom_core::spline::Knots;

    fn band() -> Band {
        Band::new(1e-9, 1e-6).unwrap()
    }

    fn knots(p: usize) -> Knots<f64> {
        knots_on(p, 0.0)
    }

    /// Clamped knots of degree `p` on `[base, base + 1]`.
    fn knots_on(p: usize, base: f64) -> Knots<f64> {
        let m = NonZeroUsize::new(p + 1).unwrap();
        Knots::new(vec![(base, m), (base + 1.0, m)], p).unwrap()
    }

    /// The loft prism's flared wall, one cell: degree one across, two up.
    fn wall() -> NurbsSurface<f64> {
        let mut control = Vec::new();
        for y in [-1.0, 1.0] {
            for (x, z) in [(1.0, 0.0), (1.75, 1.0), (1.0, 2.0)] {
                control.push(Point3::new(x, y, z));
            }
        }
        NurbsSurface::new(knots(1), knots(2), control, vec![1.0; 6]).unwrap()
    }

    /// Every cell of the chart read, its cost let go.
    fn read<T: Decide>(
        line: &geom::Line<T>,
        span: (T, T),
        chart: &NurbsSurface<T>,
        band: Band,
    ) -> Result<Vec<PatchCrossing<T>>, PatchRefusal<T>> {
        read_measured(line, span, chart, band, &mut Measure::default())
    }

    fn line(o: [f64; 3], d: [f64; 3]) -> geom::Line<f64> {
        geom::Line {
            origin: Point3::new(o[0], o[1], o[2]),
            dir: UnitVec3::new(
                Vec3::new(d[0], d[1], d[2]),
                geom_core::test_support::StandIn::Reading,
                band(),
            )
            .unwrap(),
        }
    }

    #[test]
    fn a_line_across_the_wall_crosses_it_once() {
        let l = line([0.0, 0.1, 1.1], [1.0, 0.0, 0.0]);
        let mut m = Measure::default();
        let got = read_measured(&l, (0.0, 5.0), &wall(), band(), &mut m);
        match &got {
            Ok(found) => {
                assert_eq!(found.len(), 1, "{found:?}");
                // `S_u × S_v` is `+x` on this wall.
                assert_eq!(found[0].incidence, Sign::Positive);
                let [u0, u1, v0, v1] = found[0].rect;
                let (u, v) = (0.55, 0.55);
                assert!(
                    u0 <= u && u <= u1 && v0 <= v && v <= v1,
                    "{:?}",
                    found[0].rect
                );
            }
            Err(e) => panic!("{e:?} after {m:?}"),
        }
    }

    #[test]
    fn a_line_up_the_flare_crosses_it_twice_and_one_past_it_not_at_all() {
        let up = |x: f64| {
            read(
                &line([x, 0.3, -1.0], [0.0, 0.0, 1.0]),
                (0.0, 4.0),
                &wall(),
                band(),
            )
        };
        let found = up(1.2).expect("two transverse crossings");
        let mut signs: Vec<Sign> = found.iter().map(|c| c.incidence).collect();
        signs.sort_by_key(|s| *s == Sign::Positive);
        assert_eq!(signs, [Sign::Negative, Sign::Positive], "{found:?}");
        assert!(up(2.0).expect("a line past the net").is_empty());
        // Behind the span's start: none.
        let behind = read(
            &line([1.2, 0.3, 3.0], [0.0, 0.0, 1.0]),
            (0.0, 4.0),
            &wall(),
            band(),
        );
        assert!(behind.expect("a line leaving the wall").is_empty());
    }

    #[test]
    fn a_line_through_the_cells_middle_crosses_it_once() {
        // The cell's first halvings cut at the middle of both ways, where
        // this line meets the wall: its crossing is read off them.
        let mid = wall().eval(0.5, 0.5);
        let l = line([mid.x - 1.0, mid.y + 0.2, mid.z + 0.1], [1.0, -0.2, -0.1]);
        let found = read(&l, (0.0, 5.0), &wall(), band()).expect("a transverse crossing");
        assert_eq!(found.len(), 1, "{found:?}");
    }

    /// A quarter of the unit cylinder about `z`, rational in `u`, from
    /// `+x` to `+y`, `z` from 0 to 1.
    fn quarter() -> NurbsSurface<f64> {
        let mut control = Vec::new();
        for (x, y) in [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            for z in [0.0, 1.0] {
                control.push(Point3::new(x, y, z));
            }
        }
        let h = core::f64::consts::FRAC_1_SQRT_2;
        let weights = vec![1.0, 1.0, h, h, 1.0, 1.0];
        NurbsSurface::new(knots(2), knots(1), control, weights).unwrap()
    }

    /// **A form's product encloses the exact one past the binomials an
    /// `f64` holds.** Two terms that nearly cancel: `u`-rows with a one at
    /// `i` and `i + 1`, and with a one at `k − i` and a minus one at
    /// `k − i − 1`, whose product's coefficient `k` is
    /// `(C(m, i)·C(n, k−i) − C(m, i+1)·C(n, k−i−1))/C(m+n, k)`. A
    /// lattice of such coefficients is held against the exact ones, at the
    /// degrees a patch of degree 30 reads its gradient at and past row 56
    /// in one factor. The terms' own outward rounding is wider than half
    /// an ulp, so this row does not see a weight that was rounded: the row
    /// on the weights does (`geom_core::spline::pieces`,
    /// `a_pair_of_binomials_encloses_its_integer`).
    #[test]
    fn a_forms_product_encloses_at_every_degree() {
        use crate::exact_q::Q;
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        // Pascal's rows in exact integers.
        let row = |n: usize| -> Vec<Q> {
            let one = || num_bigint::BigInt::from(1);
            let mut row = vec![one()];
            for _ in 0..n {
                let mut next = vec![one()];
                next.extend(row.windows(2).map(|w| &w[0] + &w[1]));
                next.push(one());
                row = next;
            }
            row.into_iter().map(Q::whole).collect()
        };
        let bump = |n: usize, at: usize, second: f64| Form::<Interval> {
            du: n,
            dv: 0,
            c: (0..=n)
                .map(|i| match i {
                    _ if i == at => 1.0,
                    _ if i == at + 1 => second,
                    _ => 0.0,
                })
                .map(|x| Interval::from_bounds(x, x))
                .collect(),
        };
        for (m, n) in [(30, 29), (57, 6)] {
            let (a, b, over) = (row(m), row(n), row(m + n));
            for i in (0..m).step_by(3) {
                for j in (0..n).step_by(5) {
                    let held = bump(m, i, 1.0).times(&bump(n, j, -1.0));
                    let k = i + j + 1;
                    let exact = a[i + 1].mul(&b[j]).sub(&a[i].mul(&b[j + 1])).div(&over[k]);
                    let x = held.c[k];
                    assert!(
                        exact.within(x.lo(), x.hi()),
                        "({m}, {n}) at ({i}, {j}): {x:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_line_into_a_rational_quarter_crosses_it_once_where_the_circle_is() {
        // Along `+x` at y = 0.5: the circle is at x = √0.75.
        let l = line([0.0, 0.5, 0.4], [1.0, 0.0, 0.0]);
        let found = read(&l, (0.0, 3.0), &quarter(), band()).expect("a transverse crossing");
        assert_eq!(found.len(), 1, "{found:?}");
        let (lo, hi) = found[0].advance.ends();
        let x = 0.75f64.sqrt();
        assert!(lo - 1e-6 <= x && x <= hi + 1e-6, "{found:?} against {x}");
        // `S_u × S_v` points out of the cylinder: the line leaves it.
        assert_eq!(found[0].incidence, Sign::Positive);
    }

    /// **A line through a patch's own side is met where it is**: from the
    /// cylinder's axis through the quarter's side at `+x`, and through its
    /// side at `+y`, the crossing is at parameter one, and what
    /// [`crate::curve_face::cross()`] could not read of it stands there and
    /// not at an end of the span. Red where the span's clip moves a window
    /// of no width.
    #[test]
    fn a_line_through_a_patchs_side_is_unread_where_the_side_is() {
        use crate::curve_face::cross;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let wall = geom::Surface::Nurbs(std::sync::Arc::new(quarter()));
        for to in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
            let carrier = geom::Curve3::Line(line([0.0, 0.0, 0.5], to));
            let span = crate::curve_pair::Span::new(&carrier, (0.0, 4.25_f64.sqrt()));
            let refused = cross(&span, &wall, band).expect_err("a side is not crossed whole");
            assert!(refused.found.is_empty(), "{to:?}: {refused:?}");
            for w in &refused.windows {
                let (lo, hi) = w.window;
                assert!(
                    (lo - 1.0).abs() < 1e-6 && (hi - 1.0).abs() < 1e-6,
                    "{to:?}: {refused:?}"
                );
            }
        }
    }

    #[test]
    fn an_enclosure_reads_the_crossings_a_real_does() {
        use geom_core::Interval;
        let on = |x: f64| <Interval as Real>::from_f64(x);
        let l = geom::Line {
            origin: Point3::new(on(0.0), on(0.5), on(0.4)),
            dir: UnitVec3::new(
                Vec3::new(on(1.0), on(0.0), on(0.0)),
                geom_core::test_support::StandIn::Reading,
                band(),
            )
            .unwrap(),
        };
        let chart = quarter().fixture_at(on);
        let found = read(&l, (on(0.0), on(3.0)), &chart, band()).expect("a transverse crossing");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].incidence, Sign::Positive);
        // And the twisted wall's two, one on a halving's cut.
        let (o, d) = (
            [0.9500167984823057, -0.5871610932500297, 2.65580438601809],
            [
                0.14807717914130855,
                0.40131646106520646,
                -0.9038906167759746,
            ],
        );
        let l = geom::Line {
            origin: Point3::new(on(o[0]), on(o[1]), on(o[2])),
            dir: UnitVec3::new(
                Vec3::new(on(d[0]), on(d[1]), on(d[2])),
                geom_core::test_support::StandIn::Reading,
                band(),
            )
            .unwrap(),
        };
        let chart = twisted().fixture_at(on);
        let found = read(&l, (on(0.0), on(5.85)), &chart, band()).expect("two crossings");
        assert_eq!(found.len(), 2, "{found:?}");
    }

    /// The loft prism's twisted wall: flared along its `y = −1` row,
    /// straight along its `y = 1` row.
    fn twisted() -> NurbsSurface<f64> {
        let control = [
            [1.0, -1.0, 0.0],
            [1.75, -1.0, 1.0],
            [1.0, -1.0, 2.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 2.0],
        ]
        .map(|[x, y, z]| Point3::new(x, y, z));
        NurbsSurface::new(knots(1), knots(2), control.to_vec(), vec![1.0; 6]).unwrap()
    }

    /// A line through the twisted wall twice, once at `u = 1/2` exactly:
    /// on the first halving's cut, where both halves' boundaries pass
    /// through it. Neither drops it: the near half is grown about it.
    #[test]
    fn a_crossing_on_a_halvings_cut_is_read_once() {
        let l = line(
            [0.9500167984823057, -0.5871610932500297, 2.65580438601809],
            [
                0.14807717914130855,
                0.40131646106520646,
                -0.9038906167759746,
            ],
        );
        let found = read(&l, (0.0, 5.852349955359813), &twisted(), band()).expect("two crossings");
        let mut at: Vec<f64> = found
            .iter()
            .map(|c| (c.advance.ends().0 + c.advance.ends().1) / 2.0)
            .collect();
        at.sort_by(f64::total_cmp);
        // A scan of the wall's `x` against the line's at its `(y, z)`.
        let want = [1.012_368_757, 1.463_087_489];
        assert_eq!(at.len(), 2, "{found:?}");
        for (got, want) in at.iter().zip(want) {
            assert!((got - want).abs() < 1e-4, "{found:?}");
        }
    }

    #[test]
    fn a_line_touching_the_flare_is_not_read() {
        // The flare's crest is at x = 1.375, z = 1.
        let band = band();
        let l = geom::Line {
            origin: Point3::new(1.375, 0.3, -1.0),
            dir: UnitVec3::exact_z(),
        };
        let mut m = Measure::default();
        let got = read_measured(&l, (0.0, 4.0), &wall(), band, &mut m);
        assert!(m.visits < 1000, "the cells along the touch are few: {m:?}");
        assert!(
            matches!(got, Err(PatchRefusal::Stretches { ref found, .. }) if found.is_empty()),
            "{got:?}"
        );
    }

    /// **A line along a wall's straight row is a graze**, read in few cells: a
    /// stretch with no crossing where it is within the band of the row, and
    /// nothing where it is 30 ε off, on whichever side, on a wall of 1 mm, 1 m
    /// or 100 m. The row's ends are exact or an ulp off, so the line runs along
    /// it or crosses it at a rounding's slope, and it starts on the wall or
    /// before it. Mutant: cells halved across their longer way (all but the
    /// exact ends run out of cells).
    #[test]
    fn a_line_along_a_straight_row_is_a_graze() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let eps = band.zero();
        let poses = [1e-3, 1.0, 100.0].into_iter().flat_map(|size| {
            let ulps = [0.0, f64::EPSILON, -f64::EPSILON];
            ulps.into_iter().map(move |ulp| (size, size * (1.0 + ulp)))
        });
        for (size, end) in poses {
            let mut control = Vec::new();
            for (y, x) in [(-size, end), (size, size)] {
                for (dx, z) in [(0.0, 0.0), (0.75, 1.0), (0.0, 2.0)] {
                    control.push(Point3::new(x + dx * size, y, z * size));
                }
            }
            let wall = NurbsSurface::new(knots(1), knots(2), control, vec![1.0; 6]).unwrap();
            for off in [0.0, 0.5, -0.5, 3.0, -3.0, 30.0, -30.0] {
                for (dx, dz) in [(1.0, 0.0), (0.0, 1.0), (0.8, -0.6)] {
                    for start in [-1.0, -1.5] {
                        let o = [end + off * eps * dx, start * size, off * eps * dz];
                        let l = line(o, [0.0, 1.0, 0.0]);
                        let mut m = Measure::default();
                        let got = read_measured(&l, (0.0, 3.5 * size), &wall, band, &mut m);
                        let what =
                            format!("{size}, {end:?}, {off} eps by {dx}, {dz}: {got:?}, {m:?}");
                        let graze = matches!(&got, Err(PatchRefusal::Stretches { found, .. }) if found.is_empty());
                        let clear = matches!(&got, Ok(found) if found.is_empty());
                        assert!(if off.abs() < 30.0 { graze } else { clear }, "{what}");
                        assert!(m.visits < 400, "{what}");
                    }
                }
            }
        }
    }

    /// **A reading's record holds the crossings it found and none of its
    /// regions**: the two verdicts that place each crossing inside the span,
    /// at a point and over a box whose regions are its own; and a reading
    /// that refuses holds what its stretches rest on.
    #[test]
    fn a_readings_record_holds_its_crossings_and_none_of_its_regions() {
        use geom_core::Interval;
        use geom_core::k_stats::detached;
        let l = line([0.0, 0.5, 0.4], [1.0, 0.0, 0.0]);
        let (found, at) = detached(|| read(&l, (0.0, 3.0), &quarter(), band()));
        assert_eq!(found.expect("a transverse crossing").len(), 1);
        let on = |x: f64| <Interval as Real>::from_f64(x);
        let wide = |x: f64| Interval::from_bounds(x - 1e-4, x + 1e-4);
        let boxed = geom::Line {
            origin: Point3::new(on(0.0), wide(0.5), wide(0.4)),
            dir: UnitVec3::exact_x(),
        };
        let chart = quarter().fixture_at(on);
        let (found, over) = detached(|| read(&boxed, (on(0.0), on(3.0)), &chart, band()));
        assert_eq!(found.expect("a crossing over the box").len(), 1);
        assert_eq!(at.recorded(), over.recorded());
        let placed: Vec<_> = at.recorded().verdicts.iter().map(|v| v.sign).collect();
        assert_eq!(placed, [Sign::Positive, Sign::Negative]);
        assert_eq!(at.recorded().escalations, []);

        // A box about the flare's crest line, some members past the band of
        // it and some across it: refused, on a reading a narrower box may
        // decide, which the record holds.
        let crest = geom::Line {
            origin: Point3::new(wide(1.375), on(0.3), on(-1.0)),
            dir: UnitVec3::exact_z(),
        };
        let chart = wall().fixture_at(on);
        let (got, kept) = detached(|| read(&crest, (on(0.0), on(4.0)), &chart, band()));
        let Err(PatchRefusal::Stretches { unread, .. }) = got else {
            panic!("the crest's box is not read: {got:?}");
        };
        let rests: Vec<_> = unread
            .iter()
            .filter_map(|u| match u.fault {
                MeetFault::Escalated(diag) => Some(diag),
                _ => None,
            })
            .collect();
        assert!(!rests.is_empty(), "{unread:?}");
        let logged: Vec<_> = kept
            .recorded()
            .escalations
            .iter()
            .map(|e| e.source)
            .collect();
        assert_eq!(logged, rests);
    }

    /// Degree two both ways, an interior knot at a half both ways: four
    /// cells, a ridged net.
    fn four_spans() -> NurbsSurface<f64> {
        let m = |k| NonZeroUsize::new(k).unwrap();
        let k = || Knots::new(vec![(0.0, m(3)), (0.5, m(1)), (1.0, m(3))], 2).unwrap();
        let mut control = Vec::new();
        for i in 0..4 {
            for j in 0..4 {
                let z = 0.3 * f64::from((7 * i + 3 * j) % 5) / 5.0;
                control.push(Point3::new(f64::from(i) / 3.0, f64::from(j) / 3.0, z));
            }
        }
        NurbsSurface::new(k(), k(), control, vec![1.0; 16]).unwrap()
    }

    /// The line through `S(u, v)` along its normal tilted by `tilt`, from
    /// half a metre behind it.
    fn through(s: &NurbsSurface<f64>, u: f64, v: f64, tilt: [f64; 3]) -> geom::Line<f64> {
        let jet = s.ders(u, v);
        let n = jet.du.cross(jet.dv).normalize();
        let d = (n + Vec3::new(tilt[0], tilt[1], tilt[2])).normalize();
        let o = jet.point - d * 0.5;
        line([o.x, o.y, o.z], [d.x, d.y, d.z])
    }

    /// **The cone test reads a region's parts at the chart's one scale.** A
    /// flat sheared sheet cut at `u = 0.1` into two cells of widths `0.1`
    /// and `0.9`: its gradients are the same all over, so the region of both
    /// is shown one-to-one. Red where the widths are dropped: each part's
    /// `u` derivatives are then over its own unit, nine times apart, and
    /// the joined boxes' determinants take both signs.
    #[test]
    fn a_region_of_two_unequal_parts_is_read_at_one_scale() {
        let m = |k| NonZeroUsize::new(k).unwrap();
        let across = Knots::new(vec![(0.0, m(2)), (0.1, m(1)), (1.0, m(2))], 1).unwrap();
        let mut control = Vec::new();
        for u in [0.0, 0.1, 1.0] {
            for v in [0.0, 1.0] {
                control.push(Point3::new(u + 1.5 * v, u + v, 0.0));
            }
        }
        let s = NurbsSurface::new(across, knots(1), control, vec![1.0; 6]).unwrap();
        let Cut { cells, pu, pv } = Cut::of(&s, Vec3::zero()).unwrap();
        let walk = Walk {
            frame: Frame::of(&line([1.0, 0.8, -0.5], [0.0, 0.0, 1.0])),
            span: (0.0, 1.0),
            pu,
            pv,
            band: band(),
            cut: cells,
            domain: [0.0, 1.0, 0.0, 1.0],
        };
        let region = walk.region([0.0, 1.0, 0.0, 1.0]);
        assert_eq!(region.parts.len(), 2, "a part of each cell");
        let shown = walk.one_to_one(&region, &mut Wanting::default());
        assert!(shown.is_some(), "the sheet is one-to-one");
    }

    /// **A cell's floor is asked before its halvings**: each stop says
    /// itself, and a cell that met both says the floor. Mutant: the halvings
    /// asked first.
    #[test]
    fn a_cell_at_its_floor_and_its_last_halving_says_the_floor() {
        assert_eq!(stopped(true, CELL_DEPTH - 1), None);
        assert_eq!(stopped(false, 3), Some(Unsettled::Floor));
        assert_eq!(stopped(false, CELL_DEPTH), Some(Unsettled::Floor));
        let Some(Unsettled::Spent(cap)) = stopped(true, CELL_DEPTH) else {
            panic!("a wide cell at its last halving is out of halvings")
        };
        assert_eq!(
            (cap.cap().name(), cap.spent()),
            ("patch_halvings", CELL_DEPTH)
        );
    }

    /// A square pyramid's flank pinched at its tip, the origin, `size`
    /// across: one cell, its side `u = 1` one point.
    fn pinched(size: f64) -> NurbsSurface<f64> {
        let control = [[-0.5, -0.5, -0.7], [0.5, -0.5, -0.7], [0.0; 3], [0.0; 3]]
            .map(|[x, y, z]| Point3::new(x * size, y * size, z * size))
            .to_vec();
        NurbsSurface::new(knots(1), knots(1), control, vec![1.0; 4]).unwrap()
    }

    /// **A net with a control point that is no number is refused whole**, as
    /// unreadable and on no cap, whichever of the four it is. Mutant: the
    /// extent's bounds taken past a NaN, which walks every cell and says the
    /// cap.
    #[test]
    fn a_net_with_no_number_in_it_is_refused_whole() {
        let through = line([0.1, 0.1, -1.0], [0.0, 0.0, 1.0]);
        for bad in [f64::NAN, f64::INFINITY] {
            for k in 0..4 {
                let mut control = [[-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5], [0.5, 0.5]]
                    .map(|[x, y]| Point3::new(x, y, 0.0))
                    .to_vec();
                control[k].z = bad;
                let net = NurbsSurface::new(knots(1), knots(1), control, vec![1.0; 4]).unwrap();
                let got = read(&through, (0.0, 2.0), &net, band());
                assert!(
                    matches!(got, Err(PatchRefusal::Whole(MeetFault::Unsupported { .. }))),
                    "{bad} at {k}: {got:?}"
                );
            }
        }
    }

    /// **A face says which end its walk met**, on a line beside the flank's
    /// tip, `1.5` zeros below it and half that across, with a gap too narrow
    /// for a side to fall in. A cell comes to the floor there only where it
    /// stands about the band's zero from the line and is as long as it is
    /// wide, since one flat to the band is read by its own planes. At `1` m
    /// the cells come to the floor well inside their halvings; at `10¹⁰` m the
    /// halvings run out above it; at `2.6·10⁸` m the last halving reaches it
    /// too, and the floor is said. Mutants: the halvings asked first
    /// (`2.6·10⁸` says the cap); the cap told as the floor (`10¹⁰` does).
    #[test]
    fn a_walk_past_a_tip_says_its_floor_or_its_cap() {
        let tight = Band::new(1e-9, 1.0001e-9).unwrap();
        let past = line([0.75e-9, -1.0, -1.5e-9], [0.0, 1.0, 0.0]);
        for (size, last, spent) in [
            (1.0, false, false),
            (257_508_275.568_510_92, true, false),
            (1e10, true, true),
        ] {
            let mut m = Measure::default();
            let got = read_measured(&past, (0.0, 2.0), &pinched(size), tight, &mut m);
            let Err(PatchRefusal::Stretches { unread, .. }) = got else {
                panic!("{size:e}: a line within the band of a tip is not read: {got:?}")
            };
            assert_eq!(m.depth == CELL_DEPTH, last, "{size:e}: {m:?}");
            let says = |want: fn(&Unsettled) -> bool| {
                (unread.iter()).any(|u| matches!(&u.fault, MeetFault::Unsettled(why) if want(why)))
            };
            assert_eq!(
                says(|why| matches!(why, Unsettled::Floor)),
                !spent,
                "{size:e}"
            );
            assert_eq!(
                says(|why| matches!(why, Unsettled::Spent(_))),
                spent,
                "{size:e}"
            );
        }
    }

    /// **A line touching a bowl runs out of the cells a walk may visit**, and
    /// the whole reading is refused on that cap, not on the stretches read
    /// before it.
    #[test]
    fn a_walk_along_a_touch_that_runs_out_of_cells_says_so() {
        // `z = x² + y²` over a unit square about the origin.
        let row = [(-0.5, 0.25), (0.0, -0.25), (0.5, 0.25)];
        let control = (row.iter())
            .flat_map(|x| row.map(|y| Point3::new(x.0, y.0, x.1 + y.1)))
            .collect();
        let bowl = NurbsSurface::new(knots(2), knots(2), control, vec![1.0; 9]).unwrap();
        let tight = Band::new(1e-9, 1.0001e-9).unwrap();
        // Across both of the chart's directions alike: along the touch no way of
        // halving leaves the cells long.
        let touch = line([-0.6, -0.8, 0.02], [1.0, 1.0, 0.0]);
        let got = read_measured(&touch, (0.0, 2.0), &bowl, tight, &mut Measure::default());
        let Err(PatchRefusal::Whole(MeetFault::Unsettled(Unsettled::Spent(cap)))) = got else {
            panic!("a touch is walked past its cells: {got:?}")
        };
        assert_eq!(
            (cap.cap().name(), cap.spent()),
            ("patch_cells", CELL_VISITS)
        );
    }

    #[test]
    fn a_crossing_on_a_knot_line_is_read_once() {
        // `u = 0.5` is a cut between cells: the crossing lies on both
        // cells' boundary, where neither reads it, and the near cell is
        // grown across the knot line into its neighbour.
        let s = four_spans();
        let l = through(&s, 0.5, 0.3, [0.3, -0.2, 0.0]);
        let mut m = Measure::default();
        match read_measured(&l, (0.0, 1.0), &s, band(), &mut m) {
            Ok(found) => {
                assert_eq!(found.len(), 1, "{found:?} after {m:?}");
                let [u0, u1, v0, v1] = found[0].rect;
                assert!(
                    u0 <= 0.5 && 0.5 <= u1 && v0 <= 0.3 && 0.3 <= v1,
                    "{:?}",
                    found[0].rect
                );
                let t = found[0].advance.ends();
                assert!(
                    (0.5 - t.0).abs() < 1e-5 && (t.1 - 0.5).abs() < 1e-5,
                    "{t:?}"
                );
            }
            Err(e) => panic!("{e:?} after {m:?}"),
        }
    }

    #[test]
    fn a_crossing_on_a_knot_corner_is_read_once() {
        // `(0.5, 0.5)` is the corner of all four cells.
        let s = four_spans();
        for tilt in [[0.0; 3], [0.2, 0.1, 0.0]] {
            let l = through(&s, 0.5, 0.5, tilt);
            let mut m = Measure::default();
            match read_measured(&l, (0.0, 1.0), &s, band(), &mut m) {
                Ok(found) => assert_eq!(found.len(), 1, "{tilt:?}: {found:?} after {m:?}"),
                Err(e) => panic!("{tilt:?}: {e:?} after {m:?}"),
            }
        }
    }

    /// The saddle `z = 0.6·x·y` over the unit square, its knots on
    /// `[base, base + 1]` both ways.
    fn saddle(base: f64) -> NurbsSurface<f64> {
        let k = || knots_on(1, base);
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.6),
        ];
        NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
    }

    /// **A crossing the chart's parameters do not resolve keeps the
    /// region its closing stopped at.** The saddle on knots at `10¹⁰`:
    /// one step of a parameter there is about `2·10⁻⁶`, so the found
    /// crossing's region is cut past where a part of it has a rectangle
    /// with area, and the closing reads no cut (`Closing::Unread`). Its
    /// advance is the region the narrowing left, wider than the band's
    /// zero, and still holds the crossing (`t = 1 + 0.6·x·y` on the
    /// vertical line through `(x, y)`). How wide follows the chart's
    /// parameter resolution over the line's tilt, not the band, so the
    /// row bounds it rather than pins it. On knots at zero the same
    /// crossing closes to the scalar's spread.
    #[test]
    fn a_crossing_the_charts_parameters_do_not_resolve_keeps_its_region() {
        let (x, y) = (0.43, 0.58);
        let l = line([x, y, -1.0], [0.0, 0.0, 1.0]);
        let at = 1.0 + 0.6 * x * y;
        for (base, closes) in [(0.0, true), (1e10, false)] {
            let mut m = Measure::default();
            let found = read_measured(&l, (0.0, 2.5), &saddle(base), band(), &mut m)
                .unwrap_or_else(|e| panic!("{base:e}: {e:?} after {m:?}"));
            let [c] = found[..] else {
                panic!("{base:e}: one crossing: {found:?}");
            };
            let (lo, hi) = c.advance.ends();
            // The oracle `at` is rounded, so it may fall outside the
            // bracket on either side, by at most a few scalars.
            let near = |a: f64, b: f64| a.to_bits().abs_diff(b.to_bits()) <= 4;
            assert!(
                (lo <= at || near(at, lo)) && (at <= hi || near(at, hi)),
                "{base:e}: [{lo}, {hi}] holds {at}"
            );
            if closes {
                assert!(
                    matches!(m.closing, Some(Closing::Spread)) && m.unclosed == 0,
                    "{base:e}: closed to the spread: {m:?}"
                );
                assert!(near(lo, hi), "{base:e}: [{lo}, {hi}]");
            } else {
                assert!(
                    matches!(m.closing, Some(Closing::Unread(_))) && m.unclosed == 1,
                    "{base:e}: the closing reads no cut: {m:?}"
                );
                // The cell's reach along the line is the saddle's 0.6.
                assert!(
                    band().zero() < hi - lo && hi - lo < 1e-4,
                    "{base:e}: the narrowed region's reach, past the zero and far \
                     inside the cell's: [{lo}, {hi}]"
                );
            }
        }
    }

    /// **An oracle over random patches**: rational degree-2 patches with
    /// an interior knot both ways, random heights and weights, each read
    /// by lines through a known chart point at `t = 3`, at tilts 0.8, 0.1,
    /// 1e-2 and 1e-3 off its tangent plane. Every reading that answers
    /// holds the known crossing; the counts printed are the refusals and
    /// the readings that reached the claimed-rectangle overlap rule.
    /// Measured 2026-11-25: 480 rays, 0 missed, 118 refused, 0 reached.
    /// Run: `cargo nextest run --release -p geom-brep
    /// random_rays_through_known_points --run-ignored only --no-capture`.
    #[test]
    #[ignore = "an oracle over 480 random rays; run command in the docs"]
    #[allow(clippy::cast_precision_loss)]
    fn random_rays_through_known_points_are_read_there() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut refused, mut reached, mut missed) = (0usize, 0usize, Vec::new());
        for _ in 0..120 {
            let m = |k| NonZeroUsize::new(k).unwrap();
            let k = || Knots::new(vec![(0.0, m(3)), (0.5, m(1)), (1.0, m(3))], 2).unwrap();
            let mut control = Vec::new();
            let mut w = Vec::new();
            for i in 0..4 {
                for j in 0..4 {
                    control.push(Point3::new(
                        f64::from(i) / 3.0,
                        f64::from(j) / 3.0,
                        0.4 * rnd(),
                    ));
                    w.push(0.5 + rnd());
                }
            }
            let s = NurbsSurface::new(k(), k(), control, w).unwrap();
            for tilt in [0.8, 0.1, 1e-2, 1e-3] {
                let (u, v) = (rnd(), rnd());
                let jet = s.ders(u, v);
                let n = jet.du.cross(jet.dv).normalize();
                let d = (n * tilt + jet.du.normalize()).normalize();
                let o = jet.point - d * 3.0;
                let l = line([o.x, o.y, o.z], [d.x, d.y, d.z]);
                let mut me = Measure::default();
                match read_measured(&l, (0.0, 6.0), &s, band(), &mut me) {
                    Ok(found)
                        if !found.iter().any(|c| {
                            c.advance.ends().0 <= 3.0 + 1e-5 && 3.0 - 1e-5 <= c.advance.ends().1
                        }) =>
                    {
                        missed.push((u, v, tilt, found));
                    }
                    Ok(_) => {}
                    Err(_) => refused += 1,
                }
                reached += usize::from(me.overlaps > 0);
            }
        }
        eprintln!("refused {refused}, reached the overlap rule {reached}");
        assert!(missed.is_empty(), "{missed:?}");
    }

    /// Fuzz: a box of lines the patch reads whole reads as every member
    /// does, none of them refused where the box leaves nothing, and a box it
    /// refuses with nothing on the record claims no more than that it did not
    /// settle. No member drawn so far has reached the claimed-rectangle overlap
    /// rule, the one step that no proof covers.
    #[test]
    fn a_boxs_crossings_are_every_members() {
        std::thread::scope(|scope| {
            for (k, chart) in [wall(), quarter(), twisted(), four_spans()]
                .into_iter()
                .enumerate()
            {
                scope.spawn(move || crossings_of_members(&chart, k as u64));
            }
        });
    }

    fn crossings_of_members(chart: &NurbsSurface<f64>, k: u64) {
        use geom_core::Interval;
        use geom_core::k_stats::detached;
        let mut s = 0xdead_beef_cafe_f00du64 ^ (k * 0x1_0001_0001);
        let mut unit = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        let on = |x: f64| <Interval as Real>::from_f64(x);
        let (mut read_whole, mut refused, mut wrong, mut stopped) = (0, 0, 0, 0);
        {
            let boxed_chart = chart.fixture_at(on);
            for _ in 0..80 {
                let aim = chart.eval(unit(), unit());
                let mut d = || 2.0 * unit() - 1.0;
                let d = [d(), d(), d()];
                let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let d = d.map(|x| x / n);
                let o = [aim.x - 2.0 * d[0], aim.y - 2.0 * d[1], aim.z - 2.0 * d[2]];
                let r = [1e-8, 1e-6, 1e-4, 1e-2, 5e-2][(unit() * 5.0) as usize];
                let span = (unit() * 1.99, 2.0 + 2.0 * unit());
                let wide = |x: f64| Interval::from_bounds(x - r, x + r);
                let l = geom::Line {
                    origin: Point3::new(wide(o[0]), wide(o[1]), wide(o[2])),
                    dir: UnitVec3::new(
                        Vec3::new(on(d[0]), on(d[1]), on(d[2])),
                        geom_core::test_support::StandIn::Reading,
                        band(),
                    )
                    .unwrap(),
                };
                let (over, rec) =
                    detached(|| read(&l, (on(span.0), on(span.1)), &boxed_chart, band()));
                let signs = |f: &[Sign]| {
                    let mut s = f.to_vec();
                    s.sort_by_key(|s| *s == Sign::Positive);
                    s
                };
                match &over {
                    Ok(f) => {
                        read_whole += 1;
                        let have: Vec<Sign> = f.iter().map(|c| c.incidence).collect();
                        for _ in 0..4 {
                            let mut m = |x: f64| x + (2.0 * unit() - 1.0) * r;
                            let l = line([m(o[0]), m(o[1]), m(o[2])], d);
                            match read(&l, span, chart, band()) {
                                Ok(own) => {
                                    let own: Vec<Sign> = own.iter().map(|c| c.incidence).collect();
                                    wrong += usize::from(signs(&own) != signs(&have));
                                }
                                Err(_) => {
                                    stopped += usize::from(rec.recorded().escalations.is_empty());
                                }
                            }
                        }
                    }
                    Err(PatchRefusal::Stretches { unread, .. }) => {
                        refused += 1;
                        if rec.recorded().escalations.is_empty() {
                            assert!(
                                unread
                                    .iter()
                                    .all(|u| matches!(u.fault, MeetFault::Unsettled(_))),
                                "{unread:?}"
                            );
                        }
                    }
                    Err(PatchRefusal::Whole(_)) => refused += 1,
                }
            }
        }
        assert!(read_whole > 10 && refused > 5);
        assert_eq!((wrong, stopped), (0, 0), "members read otherwise, refused");
    }
}

/// **A step that settles nothing is no judged sample, a side that a region
/// stands on is, and so is the reading that a refusal rests on**
/// ([`search_step`]).
#[cfg(all(test, feature = "probe"))]
#[allow(clippy::unwrap_used, clippy::panic)]
mod step_rows {
    use super::*;
    use geom_core::decision::Decision as _;
    use geom_core::k_stats::{MarginSample, Probe, SampleOutcome, start_recording, take_samples};

    fn band(zero: f64) -> Band {
        Band::new(zero, 10.0 * zero).unwrap()
    }

    /// `z = x² + y²` over a unit square about the origin.
    fn bowl() -> NurbsSurface<Probe> {
        let knots = || {
            let ends = core::num::NonZeroUsize::new(3).unwrap();
            geom_core::spline::Knots::new(vec![(0.0, ends), (1.0, ends)], 2).unwrap()
        };
        let row = [(-0.5, 0.25), (0.0, -0.25), (0.5, 0.25)];
        let control: Vec<Point3<f64>> = (row.iter())
            .flat_map(|x| row.map(|y| Point3::new(x.0, y.0, x.1 + y.1)))
            .collect();
        NurbsSurface::new(knots(), knots(), control, vec![1.0; 9])
            .unwrap()
            .fixture_at(Probe)
    }

    /// The bowl read along `x` at `y = 0.1` and height `z`, at the band of
    /// `zero`: what it answers, and its samples.
    fn along(z: f64, zero: f64) -> (Result<usize, PatchRefusal<Probe>>, Vec<MarginSample>) {
        let line = geom::Line {
            origin: Point3::new(-1.0, 0.1, z).map(Probe),
            dir: geom_core::UnitVec3::along(Vec3::new(Probe(1.0), Probe(0.0), Probe(0.0))),
        };
        let span = (Probe(0.0), Probe(2.0));
        start_recording();
        let got = read_measured(&line, span, &bowl(), band(zero), &mut Measure::default());
        (got.map(|found| found.len()), take_samples())
    }

    fn winding(s: &MarginSample) -> bool {
        LinePatchRead::of(s.predicate) == Some(LinePatchRead::Winding)
    }

    fn past_the_band(s: &MarginSample) -> bool {
        SplineFaceRead::of(s.predicate) == Some(SplineFaceRead::PastTheBand)
    }

    /// The least margin of a judged side among `samples`, and how many were
    /// set aside.
    fn judged(samples: &[MarginSample], of: fn(&MarginSample) -> bool) -> (f64, usize) {
        let mine = || samples.iter().filter(|s| of(s));
        let least = mine()
            .filter(|s| {
                matches!(
                    s.outcome,
                    SampleOutcome::Definite(Sign::Positive | Sign::Negative)
                )
            })
            .fold(f64::INFINITY, |least, s| least.min(s.margin.abs()));
        let aside = mine().filter(|s| s.outcome == SampleOutcome::NotShown);
        (least, aside.count())
    }

    /// Red where a side that a region is read by is set aside, which would
    /// hide a wrong one: a hundred escalations is the window that
    /// `tools/k-lint`'s rule 2 flags in.
    #[test]
    fn a_side_settled_near_the_band_stays_judged() {
        // The line dips `4e-8` into the bowl, a chord `4e-4` long: its two
        // crossings are read with sides decided near the band.
        let (got, samples) = along(0.01 + 4e-8, 1e-9);
        assert!(matches!(got, Ok(2)), "{got:?}");
        let near = 100.0 * band(1e-9).escalate();
        for (of, what) in [
            (winding as fn(&MarginSample) -> bool, "winding"),
            (past_the_band, "past the band"),
        ] {
            let (least, aside) = judged(&samples, of);
            assert!(least < near, "{what}: least judged side {least:e}");
            assert!(aside > 0, "{what}: no step set aside");
        }
        let open = (samples.iter()).filter(|s| s.outcome == SampleOutcome::Indeterminate);
        assert_eq!(
            open.count(),
            0,
            "an answer leaves no step in the gap judged"
        );
    }

    /// Red where a refusal leaves the reading that it rests on set aside.
    #[test]
    fn a_refusal_in_the_gap_is_judged() {
        // The line runs two zeros under the bowl, within the band's gap of it.
        // The walk's length goes with the band's inverse root.
        let zero = 1e-4;
        let (got, samples) = along(0.01 - 2.0 * zero, zero);
        assert!(got.is_err(), "{got:?}");
        let open = |of: fn(&MarginSample) -> bool| {
            (samples.iter())
                .filter(|s| of(s) && s.outcome == SampleOutcome::Indeterminate)
                .count()
        };
        // The region's own coefficients are judged as they were read. What
        // sent the walk there is a boundary's side, which was set aside.
        let (own, sent) = (open(past_the_band), open(winding));
        assert!(
            own > 0 && sent > 0,
            "judged in the gap: {own} own, {sent} sent"
        );
    }
}
