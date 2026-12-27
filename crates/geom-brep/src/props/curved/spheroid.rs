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
//! - **Its area is its sphere face's times the whole surface's mean
//!   stretch, less a sum over its edges** ([`OnSphere::over_the_poles`]):
//!   a parallel adds a closed form and a meridian nothing, over every
//!   loop alike, and no pole is a case. Where the face is an iso
//!   rectangle its `u`-width is one at every latitude it spans, so the
//!   area is its sphere face's times the mean over its own two latitudes
//!   ([`mean_stretch`]), which keeps a narrow band's digits.
//!
//! **Which faces.** Those of any loops whose edges are plane sections. The
//! closed form reads parallels and meridians. A face with any other is read
//! by the certified quadrature ([`aslant`]), and refuses by its kind where
//! no quadrature is held: *not yet* at a dual
//! (`work/ovoid/a-spheroid-face-with-an-edge-aslant-is-not-measured-at-a-dual.md`).
//!
//! **Lengths.** The carry back multiplies a length by between `1`, across
//! the axis, and `a/c`, along it. What says that a length is nothing (an
//! edge on its surface, a loop closed) is decided here in the face's own
//! metres, and the sphere's reader, which decides it again, is told the
//! least a carried length can be of the face's own
//! ([`Stretch::metre`]), so it refuses nothing decided here. What says
//! that a length is something (a face's width, a junction's two arcs
//! apart) the sphere decides in its own metres, and a rim's place at the
//! shape door ([`OnSphere::iso_sides`]) likewise.
//!
//! *Not yet*: the carry rounds a point at its distance from the centre,
//! so a face far smaller than its spheroid reads its anchor's offset to
//! `u·a` and not to its own extent's rounding
//! (`work/nearpoint/a-small-face-of-a-spheroid-rounds-its-offset-at-the-radius.md`).

mod aslant;

pub use aslant::{reads_by_quadrature, spheroid_face_rounds};

use geom::{Circle, Curve3, SpheroidRadii};
use geom_core::{Band, Decide, Lever, Margin, Point3, Real, Sign, Size, UnitVec3, Vec3};

use super::{
    FaceRead, IsoFamily, MaterialSign, MeridianRead, Premise, RimRead, SphereFaceRead, SphereLoop,
    SphereMetre, UnitLevel, carrier_lever, classify_as, linear_rims_at_extremes, loops_vector_area,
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

    /// What a carried length is at least, of the face's own: `1` across
    /// the axis and `c/a` along it, the lesser.
    fn metre(self) -> SphereMetre<T> {
        SphereMetre(Some(self.ratio().min(T::one())))
    }

    /// **How far a parallel stands off the spheroid**, its centre `w` from
    /// the spheroid's and its radius `r`: how far its image stands off the
    /// sphere, over the rate that grows at along the spheroid's normal
    /// there. To first order the distance itself, and nothing exactly on
    /// the spheroid. The rate is at most `a/c` or `1`, the greater, so the
    /// sphere's own reading of the image ([`Self::metre`]) is no longer.
    fn stand_off(self, w: Vec3<T>, r: T) -> T {
        let from_centre = |v: Vec3<T>| (v.norm_squared() + r.powi(2)).sqrt();
        let up = self.back(w);
        let reach = from_centre(up);
        (reach - self.radius.get()) * reach / from_centre(self.back(up))
    }

    /// A point the face holds, put as far from its sphere's nearer pole as
    /// it stands from the spheroid's: the one thing asked of it
    /// ([`super::pole_free_side`]).
    fn held(self, p: Point3<T>) -> Point3<T> {
        let k = self.axis.get();
        let height = (p - self.center).dot(k);
        let up = height.select_le_zero(-T::one(), T::one());
        let off = (p - (self.center + k * (self.polar * up))).norm();
        self.center + k * ((self.radius.get() + off) * up)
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
            // The section's extent along the axis and out from it, `c` and
            // `a` on a meridian; and `(c² − a²)·sin φ·cos φ` of one turned
            // by `φ`, whose points stand `(c − a)·φ` off at most.
            let (first, second) = conic.semi_diameters();
            let out = k.cross(n);
            let (up, across) = (
                (first.dot(k), second.dot(k)),
                (first.dot(out), second.dot(out)),
            );
            let extent = |(x, y): (T, T)| (x.powi(2) + y.powi(2)).sqrt();
            let (high, wide) = (extent(up), extent(across));
            let lean = (up.0 * across.0 + up.1 * across.1) / (high + wide);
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
            require_zero(
                RimRead::Fit,
                Margin::of(self.stand_off(w, circle.radius())),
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
        self.closed(edges, band)?;
        edges.iter().map(|e| self.edge(e, band)).collect()
    }

    /// Whether each edge ends where the next begins, in the spheroid's own
    /// metres.
    fn closed(self, edges: &[LoopEdge<T>], band: Band) -> Result<(), PropsError> {
        for (e, next) in edges.iter().zip(edges.iter().cycle().skip(1)) {
            require_on_loop(
                SphereFaceRead::LoopClosed,
                Margin::of((next.traversal_start() - e.traversal_ends().1).norm()),
                band,
            )?;
        }
        Ok(())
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
            held: held.iter().map(|&p| self.held(p)).collect(),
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
        let by = self.by;
        sphere_loops(by.center, by.radius.get(), by.metre(), &self.loops(), band)
    }

    /// The side the loops encode ([`super::sphere_loop_side`]), which the
    /// stretch keeps.
    pub(super) fn side(&self, band: Band) -> Result<MaterialSign, PropsError> {
        sphere_loop_side(
            self.by.center,
            self.by.radius.get(),
            self.by.metre(),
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
            "a spheroid meridian arc whose stored span contains a pole, the chart \
             singularity: the azimuth this edge holds constant jumps by π there",
            band,
        )
    }

    fn boundary(
        &self,
        edges: &[LoopEdge<T>],
        band: Band,
    ) -> Result<super::LinearBoundary<T, UnitLevel<T>>, PropsError> {
        let (center, radius) = (self.by.center, self.by.radius.get());
        let metre = self.by.metre();
        sphere_boundary(center, radius, metre, self.arm(), self.by.axis, edges, band)
    }

    /// **The face's area over its sphere's `a²`, off its edges.** With
    /// `w(s)` the area element's stretch at the sine `s`, `W(s) = ∫₀ˢ w` and
    /// `M = W(1)`, the form `(W(s) − M·s) dφ` is smooth over the whole
    /// sphere, being zero at both poles, and what `w − M` integrates to over
    /// the face is less its integral along the boundary. It is zero along a
    /// meridian, and along a parallel the turn times [`off_the_chord`]. So
    /// the area is `M` times the sphere face's, less the parallels' sum, over
    /// every loop alike.
    fn over_the_poles(
        &self,
        b: &super::LinearBoundary<T, UnitLevel<T>>,
        sphere_area: T,
        sense: crate::FaceSense,
    ) -> T {
        let ratio = self.by.ratio();
        let whole = mean_to_the_pole(ratio, UnitLevel(T::zero(), T::one()));
        let parallels = self
            .loops
            .iter()
            .flatten()
            .zip(&b.sides)
            .filter(|&(_, side)| *side == IsoFamily::V)
            .map(|(e, _)| e.t1 - e.t0);
        let sum = parallels.zip(&b.rims).fold(T::zero(), |sum, (turn, rim)| {
            let turn = match rim.d_u_sign {
                NonzeroSign::Positive => turn,
                NonzeroSign::Negative => -turn,
            };
            sum + turn * off_the_chord(ratio, whole, rim.level)
        });
        whole * sphere_area - self.by.radius.get().powi(2) * sense.signed(sum)
    }

    /// **The face's two extreme latitudes, where it is an iso rectangle on
    /// the side its bit says**, and `None` where it is not. A rim whose
    /// interior is above it bounds the face from below, and one whose
    /// interior is below it from above.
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
        b: &super::LinearBoundary<T, UnitLevel<T>>,
        sense: crate::FaceSense,
        band: Band,
    ) -> Result<Option<[UnitLevel<T>; 2]>, PropsError> {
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
                    return Ok(None);
                }
            } else {
                (ends[end], stated[end]) = (rim.level, true);
            }
        }
        let [lo, hi] = ends;
        for &level in &b.levels {
            if above(lo, level)? == Sign::Negative || above(level, hi)? == Sign::Negative {
                return Ok(None);
            }
        }
        Ok(Some(ends))
    }

    /// The sphere's face that the loops bound.
    fn region(
        &self,
        sense: crate::FaceSense,
        band: Band,
    ) -> Result<super::SphereRegion<T>, PropsError> {
        let by = self.by;
        sphere_region(
            by.center,
            by.radius.get(),
            by.metre(),
            self.arm(),
            by.axis.get(),
            &self.loops(),
            &self.held,
            None,
            sense,
            band,
        )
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
        let region = self.region(sense, band)?;
        let b = iso_or_unbuilt(self.boundary(&self.loops.concat(), band))?;
        // The sum over the edges is right for every face, so one whose
        // latitudes are in the band of a rectangle's takes it.
        let rectangle = match self.latitudes(&b, sense, band) {
            Err(PropsError::Escalated { .. }) => None,
            read => read?,
        };
        // The face's width from below: its sphere face's, whose area
        // shrinks on an oblate spheroid by at least the element's stretch
        // at the mean of its sines, the element being convex in the sine
        // there, and whose boundary only shortens; a prolate one shrinks no
        // length. The mean is the middle one on a rectangle, and off it the
        // normal's mean along the axis, which the loops' vector area is. The
        // width is not read off the area: at `Sym` that is a form too
        // long to decide where a box leaves the width open.
        let mean = match rectangle {
            Some([lo, hi]) => (lo.0 + hi.0) * T::from_f64(0.5),
            None => sense.signed(region.vector_area.dot(by.axis.get())) / region.area,
        };
        let cos_sq = (T::one() - mean.powi(2)).max(T::zero());
        let shrunk = area_stretch_sq(by.ratio(), mean, cos_sq);
        let width = region.area * shrunk.sqrt().min(T::one());
        if region_width_side(
            SphereFaceRead::FaceArea,
            width,
            region.length,
            by.radius.get(),
            band,
        )? != Sign::Positive
        {
            return Err(PropsError::DegenerateFace);
        }
        let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
        let vector_area = loops_vector_area(loops, anchor.lever)?;
        let images = self.loops.iter().flatten();
        let own = loops.iter().copied().flatten();
        let strips = own
            .zip(images)
            .fold(T::zero(), |sum, (e, image)| sum + by.strip(e, image));
        let slack = by.slack(strips);
        let area = match rectangle {
            Some([lo, hi]) => region.area * mean_stretch(by.ratio(), lo, hi),
            None => self.over_the_poles(&b, region.area, sense),
        };
        Ok(FaceContribution {
            flux: anchor.from(Point3::origin()).dot(vector_area)
                + by.ratio() * region.shape_term
                + slack.flux,
            area: area + slack.area,
        })
    }
}

/// The mean of the area element's stretch from `at` up to the north pole.
fn mean_to_the_pole<T: Real>(ratio: T, at: UnitLevel<T>) -> T {
    mean_stretch(ratio, at, UnitLevel(T::one(), T::zero()))
}

/// `W(s) − M·s` at a latitude ([`OnSphere::over_the_poles`]), `whole` being
/// `M`. It is odd in the sine, and `(1 − s)·(M − m)` north of the equator,
/// `m` the mean of `w` from there to the pole: nothing near a pole is
/// differenced but the two means.
fn off_the_chord<T: Real>(ratio: T, whole: T, at: UnitLevel<T>) -> T {
    let up = at.0.select_le_zero(-T::one(), T::one());
    let sin = at.0.abs();
    let rise = at.1.powi(2) / (T::one() + sin);
    up * rise * (whole - mean_to_the_pole(ratio, UnitLevel(sin, at.1)))
}

/// The square of a spheroid's area element over its sphere's, `w² = κ²·cos²v
/// + sin²v`, at the latitude of this sine and squared cosine.
fn area_stretch_sq<T: Real>(ratio: T, sin: T, cos_sq: T) -> T {
    ratio.powi(2) * cos_sq + sin.powi(2)
}

/// How many times [`mean_stretch`]'s argument is quartered: enough that what
/// the [`TERMS`] kept leave out is under `1e-31` of the mean, at every pair of
/// latitudes and every ratio to 1e8 either way.
// work-bound: unspendable — every halving runs, and the result's bits are this many terms'
const HALVINGS: usize = 10;

/// The powers its series keeps. Fewer would want more halvings, each a root
/// and three products, for the same remainder.
// work-bound: unspendable — every term is summed, and the result's bits are this many terms'
const TERMS: u16 = 5;

/// [`mean_stretch`] between two latitudes, each its sine and its cosine.
pub(in crate::props) fn mean_between<T: Real>(ratio: T, lo: (T, T), hi: (T, T)) -> T {
    mean_stretch(ratio, UnitLevel(lo.0, lo.1), UnitLevel(hi.0, hi.1))
}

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
    let square = |l: UnitLevel<T>| area_stretch_sq(ratio, l.0, l.1.powi(2));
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
