//! **A spheroid face, read on its sphere.** A spheroid of radii `(a, c)`
//! is the sphere of radius `a` about its centre stretched by `c/a` along
//! its axis, and the stretch carries the sphere's chart, normals' side,
//! poles and iso curves to the spheroid's at the same `(u, v)`. So a face
//! is carried back to the sphere ([`OnSphere`]) and read there by the
//! sphere's own closed forms ([`super::sphere_region`],
//! [`super::sphere_loop_side`]), and its measures carried forward:
//!
//! - **Its shape term is `c/a` times its sphere face's**, a stretch's
//!   determinant: `S(p) = ∫(x − p)·n dA` is three times the volume of the
//!   cone from `p` over the face, and the stretch carries the anchor, the
//!   mean of the face's vertices, to the anchor. Its position term reads
//!   the face's own vector area.
//! - **Its area is its sphere face's times a mean stretch**
//!   ([`mean_stretch`]), a function of its two latitudes alone, since an
//!   iso rectangle's `u`-width is one at every latitude it spans.
//!
//! **Which faces.** The volume needs each edge to be a plane section,
//! whose image is a circle; the area needs an iso rectangle. A face
//! carries both or neither, so what is read is an iso rectangle, and any
//! other face refuses by its kind.
//!
//! **Lengths.** The carry multiplies a length by between `1` and `a/c`.
//! What a refusal or a coincidence says of the stored record (an edge on
//! its surface, a loop closed, a face with a width) is decided here in the
//! face's own metres; the sphere's premises are decided again on the
//! sphere, where an oblate face's stand-offs read longer by up to `a/c`
//! and so refuse sooner.
//!
//! *Not yet*: the carry rounds a point at its distance from the centre,
//! so a face far smaller than its spheroid reads its anchor's offset to
//! `u·a` and not to its own extent's rounding
//! (`work/nearpoint/a-small-face-of-a-spheroid-rounds-its-offset-at-the-radius.md`).

use geom::{Circle, Curve3, SpheroidRadii};
use geom_core::{Band, Decide, Lever, Margin, Point3, Real, Sign, Size, UnitVec3, Vec3};

use super::{
    FaceRead, IsoFamily, MaterialSign, MeridianRead, Premise, RimRead, SphereFaceRead, SphereLoop,
    UnitLevel, carrier_lever, classify_as, linear_rims_at_extremes, loops_vector_area,
    region_width_side, require_on_loop, require_rim_incidence, require_zero, sphere_boundary,
    sphere_loop_side, sphere_loops, sphere_one_chart_branch, sphere_region,
};
use crate::props::{FaceContribution, LoopEdge, PropsCheck, PropsError, loops_anchor};
use geom_core::NonzeroSign;

/// The refusal of a spheroid face that no closed form here reads.
fn unbuilt() -> PropsError {
    PropsError::KindUnbuilt {
        kind: geom::SurfaceKind::Spheroid,
    }
}

/// `read`, a face that is no iso rectangle refused by its kind.
fn iso_or_unbuilt<A>(read: Result<A, PropsError>) -> Result<A, PropsError> {
    read.map_err(|e| match e {
        PropsError::NotIsoRectangle { .. } => unbuilt(),
        other => other,
    })
}

/// **The stretch that carries a sphere to its spheroid**, read backward.
#[derive(Clone, Copy)]
pub(super) struct Stretch<T: Real> {
    center: Point3<T>,
    axis: UnitVec3<T>,
    /// `a`, the sphere's radius.
    radius: Size<T>,
    /// `c`.
    polar: T,
    arm: Lever<T>,
}

impl<T: Decide> Stretch<T> {
    pub(super) fn of(frame: geom::Frame<T>, radii: SpheroidRadii<T>) -> Self {
        Self {
            center: frame.origin(),
            axis: frame.axis_unit(),
            radius: radii.equatorial(),
            polar: radii.polar_radius(),
            arm: crate::curvature_arm::stretched_sphere_arm(radii),
        }
    }

    /// The sphere's curvature arm.
    pub(super) fn arm(self) -> Lever<T> {
        self.arm
    }

    /// `c/a`.
    fn ratio(self) -> T {
        self.polar / self.radius.get()
    }

    /// The most a length on the sphere grows by as it is carried forward.
    fn growth(self) -> T {
        self.ratio().max(T::one())
    }

    /// What the carry adds to an offset `v`: its height, over `c/a` less
    /// itself, along the axis. Exactly nothing at equal radii.
    fn moves(self, v: Vec3<T>) -> Vec3<T> {
        let k = self.axis.get();
        k * (v.dot(k) * ((self.radius.get() - self.polar) / self.polar))
    }

    /// `v` carried back.
    fn back(self, v: Vec3<T>) -> Vec3<T> {
        v + self.moves(v)
    }

    /// `p` carried back to the sphere's own space.
    fn point(self, p: Point3<T>) -> Point3<T> {
        p + self.moves(p - self.center)
    }

    /// **`e` carried back**: a parallel or a meridian, whose image is a
    /// circle of the sphere at the same parameter, with its vertices'
    /// stored points. Its incidence is decided in the spheroid's own
    /// metres.
    ///
    /// # Errors
    ///
    /// [`PropsError::NotIsoRectangle`] for any other edge;
    /// [`PropsError::OffSurface`] for a circle round the axis that is no
    /// parallel of the spheroid; [`PropsError::Escalated`] in the band.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic's centre frame, whose image is the carried circle's: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn edge(self, e: &LoopEdge<T>, band: Band) -> Result<LoopEdge<T>, PropsError> {
        let other = PropsError::NotIsoRectangle {
            what: "a spheroid's edge that is no circle and no ellipse on a parallel or a meridian",
        };
        let Some(conic) = e.carrier.conic() else {
            return Err(other);
        };
        let (k, radius) = (self.axis.get(), self.radius.get());
        let frame = conic.frame();
        let (n, w) = (frame.axis(), frame.origin() - self.center);
        let lever = carrier_lever(e);
        let round = classify_as(
            FaceRead::CircleAxisClass,
            Margin::levered(n.dot(k), lever),
            band,
            PropsCheck::Inventory,
        )?;
        let circle = if round == Sign::Zero {
            // The section's extent along the axis and out from it, and how
            // far the two are from its own principal directions: a
            // meridian's are `c`, `a` and nothing.
            let (first, second) = conic.semi_diameters();
            let out = k.cross(n);
            let (up, across) = (
                (first.dot(k), second.dot(k)),
                (first.dot(out), second.dot(out)),
            );
            let extent = |(x, y): (T, T)| (x.powi(2) + y.powi(2)).sqrt();
            let (high, wide) = (extent(up), extent(across));
            let lean = (up.0 * across.0 + up.1 * across.1) / (high * wide).sqrt();
            require_zero(
                MeridianRead::Great,
                Margin::of(
                    w.norm()
                        .max((high - self.polar).abs())
                        .max((wide - radius).abs())
                        .max(lean.abs()),
                ),
                band,
                Premise::Inventory,
            )?;
            Circle::new(
                frame
                    .turned_onto(self.back(first))
                    .with_origin(self.point(frame.origin())),
                self.radius,
            )
        } else {
            let Curve3::Circle(circle) = e.carrier else {
                return Err(other);
            };
            require_rim_incidence(w, n, lever, k, band)?;
            let fit = (self.back(w).norm_squared() + circle.radius().powi(2)).sqrt() - radius;
            require_zero(
                RimRead::Fit,
                Margin::of(fit * self.growth()),
                band,
                Premise::OnSurface,
            )?;
            circle.placed(|at| at.with_origin(self.point(at.origin())))
        };
        Ok(LoopEdge {
            carrier: Curve3::Circle(circle),
            vertices: e.vertices.as_ref().map(|v| v.moved(|p| self.point(p))),
            ..e.clone()
        })
    }

    /// A loop carried back ([`Self::edge`]), its closure decided in the
    /// spheroid's metres.
    fn edges(self, edges: &[LoopEdge<T>], band: Band) -> Result<Vec<LoopEdge<T>>, PropsError> {
        for (e, next) in edges.iter().zip(edges.iter().cycle().skip(1)) {
            require_on_loop(
                SphereFaceRead::LoopClosed,
                Margin::of((next.traversal_start() - e.traversal_ends().1).norm()),
                band,
            )?;
        }
        edges.iter().map(|e| self.edge(e, band)).collect()
    }

    /// [`Self::carried`], a face of any other edge refused by its kind.
    pub(super) fn face(
        self,
        loops: &[&[LoopEdge<T>]],
        held: &[Point3<T>],
        band: Band,
    ) -> Result<OnSphere<T>, PropsError> {
        iso_or_unbuilt(self.carried(loops, held, band))
    }

    /// **A face carried back**: its loops, and the points it holds.
    ///
    /// # Errors
    ///
    /// As [`Self::edge`]; [`PropsError::SphereLoop`] for a loop that does
    /// not close.
    pub(super) fn carried(
        self,
        loops: &[&[LoopEdge<T>]],
        held: &[Point3<T>],
        band: Band,
    ) -> Result<OnSphere<T>, PropsError> {
        Ok(OnSphere {
            by: self,
            loops: loops
                .iter()
                .map(|edges| self.edges(edges, band))
                .collect::<Result<_, _>>()?,
            held: held.iter().map(|&p| self.point(p)).collect(),
        })
    }
}

/// The poles' latitudes, south first.
fn poles<T: Real>() -> [UnitLevel<T>; 2] {
    [-T::one(), T::one()].map(|sin| UnitLevel(sin, T::zero()))
}

/// The whole spheroid's flux and area against its chart normal: three
/// times `4/3·πa²c`, and its sphere's area at its mean stretch.
pub(super) fn whole<T: Real>(equatorial: T, polar: T) -> (T, T) {
    let sphere = T::from_f64(4.0) * T::pi() * equatorial.powi(2);
    let [south, north] = poles();
    (
        sphere * polar,
        sphere * mean_stretch(polar / equatorial, south, north),
    )
}

/// **A spheroid's face on its sphere** ([`Stretch`]): the loops of circles
/// that the stretch carries to its own.
pub(super) struct OnSphere<T: Real> {
    by: Stretch<T>,
    loops: Vec<Vec<LoopEdge<T>>>,
    held: Vec<Point3<T>>,
}

impl<T: Decide> OnSphere<T> {
    fn loops(&self) -> Vec<&[LoopEdge<T>]> {
        self.loops.iter().map(Vec::as_slice).collect()
    }

    fn arm(&self) -> Lever<T> {
        self.by.arm()
    }

    /// Each loop's Gauss–Bonnet terms on the sphere.
    pub(super) fn gauss(&self, band: Band) -> Result<Vec<SphereLoop<T>>, PropsError> {
        sphere_loops(self.by.center, self.by.radius.get(), &self.loops(), band)
    }

    /// The side the loops encode ([`super::sphere_loop_side`]), which the
    /// stretch keeps.
    pub(super) fn side(&self, band: Band) -> Result<MaterialSign, PropsError> {
        sphere_loop_side(
            self.by.center,
            self.by.radius.get(),
            self.arm(),
            self.by.axis.get(),
            &self.loops(),
            &self.held,
            band,
        )
    }

    /// Each edge's iso family, in loop order, over every loop, where every
    /// rim is at one of the extremes ([`super::iso_rectangle_sides`]).
    pub(super) fn iso_sides(&self, band: Band) -> Result<Vec<IsoFamily>, PropsError> {
        let edges = self.loops.concat();
        let b = self.boundary(&edges, band)?;
        linear_rims_at_extremes(&b, band)?;
        Ok(b.sides)
    }

    /// [`super::require_one_chart_branch`] over every loop.
    pub(super) fn one_chart_branch(&self, band: Band) -> Result<(), PropsError> {
        sphere_one_chart_branch(
            self.by.center,
            self.by.radius.get(),
            self.arm(),
            self.by.axis.get(),
            &self.loops.concat(),
            band,
        )
    }

    fn boundary(
        &self,
        edges: &[LoopEdge<T>],
        band: Band,
    ) -> Result<super::LinearBoundary<T, UnitLevel<T>>, PropsError> {
        let (center, radius) = (self.by.center, self.by.radius.get());
        sphere_boundary(center, radius, self.arm(), self.by.axis, edges, band)
    }

    /// **The face's two extreme latitudes, where it is an iso rectangle on
    /// the side its bit says.** A rim whose interior is above it bounds
    /// the face from below, and one whose interior is below it from above.
    /// The face is a rectangle where the first are all at one latitude
    /// `lo`, the second at one latitude `hi`, and no edge leaves `[lo,
    /// hi]`. With none of the first the face runs to the south pole, and
    /// with none of the second to the north. Its `u`-width changes only at
    /// a rim, so it is one number between them; and past `lo` or `hi`,
    /// where no edge is, it is none or the whole turn, and is none beside
    /// a rim that bounds the face there.
    ///
    /// The bit is one the sphere has held against the boundary
    /// ([`super::sphere_region`]), or that the boundary does not encode.
    fn latitudes(
        &self,
        sense: crate::FaceSense,
        band: Band,
    ) -> Result<[UnitLevel<T>; 2], PropsError> {
        let b = iso_or_unbuilt(self.boundary(&self.loops.concat(), band))?;
        let (a, c) = (self.by.radius.get(), self.by.polar);
        // How far `to` stands above `from` on the meridian's section, its
        // chord in the spheroid's metres.
        let above = |from: UnitLevel<T>, to: UnitLevel<T>| {
            let rise = to.0 - from.0;
            let chord = ((rise * c).powi(2) + ((to.1 - from.1) * a).powi(2)).sqrt();
            classify_as(
                RimRead::Level,
                Margin::of(rise.select_le_zero(-chord, chord)),
                band,
                PropsCheck::Inventory,
            )
        };
        let mut ends = poles();
        let mut stated = [false, false];
        for rim in &b.rims {
            let up = (rim.d_u_sign == NonzeroSign::Positive) == sense.same_sense();
            let end = usize::from(!up);
            if stated[end] {
                if above(ends[end], rim.level)? != Sign::Zero {
                    return Err(unbuilt());
                }
            } else {
                (ends[end], stated[end]) = (rim.level, true);
            }
        }
        let [lo, hi] = ends;
        for &level in &b.levels {
            if above(lo, level)? == Sign::Negative || above(level, hi)? == Sign::Negative {
                return Err(unbuilt());
            }
        }
        Ok(ends)
    }

    /// **The face's flux about the world origin and its area** (the module
    /// docs), `loops` its own.
    pub(super) fn measure(
        &self,
        loops: &[&[LoopEdge<T>]],
        sense: crate::FaceSense,
        band: Band,
    ) -> Result<FaceContribution<T>, PropsError> {
        let by = self.by;
        let region = sphere_region(
            by.center,
            by.radius.get(),
            self.arm(),
            by.axis.get(),
            &self.loops(),
            &self.held,
            None,
            sense,
            band,
        )?;
        let [lo, hi] = self.latitudes(sense, band)?;
        let area = region.area * mean_stretch(by.ratio(), lo, hi);
        // The face's width, its boundary's length read from above.
        let greatest = by.radius.get().max(by.polar);
        let length = region.length * by.growth();
        if region_width_side(SphereFaceRead::FaceArea, area, length, greatest, band)?
            != Sign::Positive
        {
            return Err(PropsError::DegenerateFace);
        }
        let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
        let vector_area = loops_vector_area(loops, anchor.lever)?;
        Ok(FaceContribution {
            flux: anchor.from(Point3::origin()).dot(vector_area) + by.ratio() * region.shape_term,
            area,
        })
    }
}

/// How many times [`mean_stretch`]'s argument is quartered.
// work-bound: unspendable — every halving runs, and the result's bits are this many terms'
const HALVINGS: usize = 10;

/// The powers its series keeps.
// work-bound: unspendable — every term is summed, and the result's bits are this many terms'
const TERMS: u16 = 5;

/// **The mean over an iso rectangle of a spheroid's area element over its
/// sphere's**, for `ratio = c/a` and the rectangle's two latitudes.
///
/// The spheroid's element at the latitude of sine `s` is `w(s) = √(κ²(1 −
/// s²) + s²)` times its sphere's, `κ = c/a`, and the sphere's element is
/// uniform in `s`, so the mean is `∫w ds/(s₁ − s₀)`. With `Δ = s₁ − s₀`, `M
/// = w₀ + w₁`, `x = (1 − κ²)Δ²/M²` and `B(x) = Σ xⁿ/(2n + 3)`, which is
/// `(atanh √x/√x − 1)/x`, it is
///
/// ```text
/// ( w₀² + w₁² + (1 − x)·M²/2 + 2κ²·x·B(x) ) / 2M
/// ```
///
/// One form at every pair of radii. `x < 1` always; it is positive on an
/// oblate spheroid, negative on a prolate one and zero at equal radii,
/// where nothing is divided by it and `B` is analytic: the arcsine and the
/// area hyperbolic tangent of the textbook's two forms are both its `x·B`.
/// Every other term is positive, and the last is at most `2κ²`, so the
/// reading keeps its digits but for about `c/a` of an ulp's on a slender
/// prolate face. Nor does it difference the latitudes' antiderivatives, so
/// a narrow band keeps its digits too.
///
/// `B` is read by halving its angle: `B(x) = q² + 2q³·B(q²x)`, `q = 1/(1 +
/// √(1 − x))`, every term positive, each step the root's logarithm halved
/// and then `x` quartered. After [`HALVINGS`] of them its series is cut at
/// [`TERMS`], and what is left out is bounded ([`Real::left_out`]). Only
/// roots and rational steps are taken, so every scalar that encloses
/// encloses it.
fn mean_stretch<T: Real>(ratio: T, lo: UnitLevel<T>, hi: UnitLevel<T>) -> T {
    let (one, two) = (T::one(), T::from_f64(2.0));
    let square = |l: UnitLevel<T>| (ratio * l.1).powi(2) + l.0.powi(2);
    let (sq0, sq1) = (square(lo), square(hi));
    let (w0, w1) = (sq0.sqrt(), sq1.sqrt());
    let sum_sq = (w0 + w1).powi(2);
    let rise = (hi.0 - lo.0).powi(2);
    let x = (one - ratio) * (one + ratio) * rise / sum_sq;
    // `(1 − x)·M²`, as two terms that are never negative: `2(w₀w₁ + p₀·p₁)`
    // for the two points `p = (κ cos v, s)` of length `w`, and `κ²` times
    // the squared chord between the latitudes.
    let dot = ratio.powi(2) * lo.1 * hi.1 + lo.0 * hi.0;
    let rest =
        two * (w0 * w1 + dot).max(T::zero()) + ratio.powi(2) * (rise + (hi.1 - lo.1).powi(2));
    let mut root = (rest / sum_sq).sqrt();
    // `B = at + by·B(x)` at each step's own `x`.
    let (mut at, mut by) = (T::zero(), one);
    for _ in 0..HALVINGS {
        let q = one / (one + root);
        at = at + by * q.powi(2);
        by = by * two * q.powi(3);
        root = (two / (one + one / root)).sqrt();
    }
    let small = one - root.powi(2);
    let series = (0..TERMS).rev().fold(T::zero(), |sum, n| {
        sum * small + one / T::integer(2 * n + 3)
    });
    let left =
        small.abs().powi(i32::from(TERMS)) / (T::integer(2 * TERMS + 3) * (one - small.abs()));
    let b = at + by * (series + left.left_out());
    (sq0 + sq1 + rest / two + two * ratio.powi(2) * x * b) / (two * (w0 + w1))
}
