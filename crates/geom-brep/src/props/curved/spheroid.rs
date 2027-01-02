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
//!   stretch, less a sum over its edges** ([`IsoFace::over_the_poles`]):
//!   a parallel adds a closed form and a meridian nothing, over every
//!   loop and every join that closes it alike, and no pole is a case.
//!   Where the face is an iso rectangle its `u`-width is one at every
//!   latitude it spans, so the area is its sphere face's times the mean
//!   over its own two latitudes ([`mean_stretch`]), which keeps a narrow
//!   band's digits. An enclosure there is where the two readings meet.
//!
//! **Which faces.** Those of any loops whose edges are plane sections. The
//! closed form reads parallels and meridians. A face with any other is read
//! by the certified quadrature ([`aslant`]). Where none is held it refuses by
//! its kind, and at a dual it is read by the rule that gives every face its
//! rates ([`rule`]).
//!
//! **Lengths.** The carry back multiplies a length by between `1`, across
//! the axis, and `a/c`, along it. What says that a length is nothing (an
//! edge on its surface, a loop closed) is decided here in the face's own
//! metres, and nothing decides it again. The circles that the sphere's
//! reader is given lie on the sphere, and those that its chart is asked
//! are iso circles ([`IsoEdge`]). A loop's closure it does read again, told
//! the least that a carried length can be of the face's own
//! ([`Stretch::metre`]), so it refuses none decided here. What says
//! that a length is something (a face's width, a junction's two arcs
//! apart) the sphere decides in its own metres, and a rim's place at the
//! shape door ([`IsoFace::iso_sides`]) likewise.
//!
//! *Not yet*: the carry rounds a point at its distance from the centre,
//! so a face far smaller than its spheroid reads its anchor's offset to
//! `u·a` and not to its own extent's rounding
//! (`work/nearpoint/a-small-face-of-a-spheroid-rounds-its-offset-at-the-radius.md`).

mod apart;
mod aslant;
mod carried;
mod rule;

pub use aslant::{reads_by_quadrature, spheroid_face_rounds};

use geom::{Curve3, Frame, SpheroidRadii};
use geom_core::{Band, Decide, Lever, Margin, Point3, Real, RestsOn, Sign, Size, UnitVec3, Vec3};

use super::{
    FaceRead, IsoFamily, MaterialSign, MeridianRead, Premise, RimRead, SphereFaceRead, SphereLoop,
    SphereMetre, UnitLevel, carrier_lever, classify_as, linear_rims_at_extremes, loops_vector_area,
    region_width_side, require_on_loop, require_rim_incidence, require_zero, sphere_boundary,
    sphere_loop_side, sphere_loops, sphere_one_chart_branch, sphere_region,
};
use crate::props::{
    FaceContribution, LoopEdge, PropsCheck, PropsError, loops_anchor, state_vertex_points,
};
use carried::{Carried, Round, Slack, Strip};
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

    /// **`e` carried back**: a parallel or a meridian, read as a circle of
    /// the sphere at the same parameter ([`carried`]). Its incidence is
    /// decided in the spheroid's own metres.
    ///
    /// # Errors
    ///
    /// [`PropsError::NotIsoRectangle`] for any other edge;
    /// [`PropsError::OffSurface`] for a circle round the axis that is no
    /// parallel of the spheroid; [`PropsError::Escalated`] in the band.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic's centre frame, whose place the band decides: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn edge(self, e: &LoopEdge<T>, band: Band) -> Result<IsoEdge<T>, PropsError> {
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
        let meridian = round == Sign::Zero;
        let image = self.image(conic);
        let (read, by_plane) = if meridian {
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
            // The stretch keeps a plane through the axis, to the band.
            let round = Round::great(&image, frame.turned_onto(image.p).with_origin(self.center));
            (round, round)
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
            let of = |axis| Round::about_axis(&image, axis, self.center, circle.radius() / radius);
            (of(image.axis()), of(image.n))
        };
        // The iso circle that it is decided to be: that one turned about the
        // centre, and moved along its axis.
        let axis = read.frame.axis();
        let axis_off = |read: &Round<T>| {
            let axis = read.frame.axis();
            if meridian {
                axis.dot(k).abs() + read.height.abs()
            } else {
                axis.cross(k).norm()
            }
        };
        let iso = if meridian {
            let across = axis - k * axis.dot(k);
            let about = Frame::new(self.center, across, read.frame.u_ref());
            Round::great_about(about)
        } else {
            let up = k * axis.dot(k).select_le_zero(-T::one(), T::one());
            let about = Frame::new(self.center, up, read.frame.u_ref());
            read.about(about)
        };
        Ok(IsoEdge {
            iso: self.placed(e, &iso)?,
            carried: self.read_as(e, &image, &read, axis_off(&read))?,
            by_plane: self.read_as(e, &image, &by_plane, axis_off(&by_plane))?,
        })
    }

    /// A loop carried back ([`Self::edge`]), its closure decided in the
    /// spheroid's metres.
    fn edges(self, edges: &[LoopEdge<T>], band: Band) -> Result<Vec<IsoEdge<T>>, PropsError> {
        self.closed(edges, band)?;
        let edges = with_vertices(edges);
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
    ) -> Result<IsoFace<T>, PropsError> {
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
    ) -> Result<IsoFace<T>, PropsError> {
        let mut iso = Vec::new();
        let (mut carried, mut by_plane) = (Vec::new(), Vec::new());
        for lp in loops {
            let (mut own, mut planes) = (Vec::new(), Vec::new());
            for e in self.edges(lp, band)? {
                iso.push(e.iso);
                own.push(e.carried);
                planes.push(e.by_plane);
            }
            carried.push(own);
            by_plane.push(planes);
        }
        let [on, by_planes] = [carried, by_plane].map(|loops| self.on_sphere(loops, held));
        Ok(IsoFace { on, by_planes, iso })
    }

    /// **The side that a face's loops encode** ([`OnSphere::side`]), its
    /// edges any plane sections: one that is no parallel and no meridian is
    /// read as the measure reads it ([`Round::of`]), and is on the
    /// spheroid where the bound on its distance over its whole turn is
    /// nothing to the band. The circles bound the side as the edges do; what
    /// they leave out moves only a measure.
    ///
    /// # Errors
    ///
    /// [`PropsError::KindUnbuilt`] for an edge that is no conic;
    /// [`PropsError::OffSurface`] for one off the spheroid;
    /// [`PropsError::Escalated`] in the band; and as [`OnSphere::side`].
    pub(super) fn side(
        self,
        surface: &geom::Surface<T>,
        loops: &[&[LoopEdge<T>]],
        held: &[Point3<T>],
        band: Band,
    ) -> Result<MaterialSign, PropsError> {
        let any = |e: &LoopEdge<T>| {
            if let Ok(iso) = self.edge(e, band) {
                return Ok(iso.carried);
            }
            let conic = e.carrier.conic().ok_or_else(unbuilt)?;
            let form = crate::implicit::conic_form_sup(surface, conic).ok_or_else(unbuilt)?;
            // `||Dξ| − a| ≤ | |Dξ|² − a² |/a`, `D` the carry back, and a
            // length is at most the greater of `1` and `c/a` of its own.
            let off = form / self.radius.get() * self.ratio().max(T::one());
            require_zero(RimRead::Fit, Margin::of(off), band, Premise::OnSurface)?;
            let image = self.image(conic);
            let round = Round::of(&image, self.center, image.radius());
            self.read_as(e, &image, &round, T::zero())
        };
        let mut carried = Vec::with_capacity(loops.len());
        for lp in loops {
            self.closed(lp, band)?;
            let edges = with_vertices(lp);
            carried.push(edges.iter().map(any).collect::<Result<Vec<_>, _>>()?);
        }
        self.on_sphere(carried, held).side(band)
    }

    /// The face whose loops the sphere reads as these.
    fn on_sphere(self, loops: Vec<Vec<Carried<T>>>, held: &[Point3<T>]) -> OnSphere<T> {
        let strips = loops
            .iter()
            .flatten()
            .fold(T::zero(), |sum, e| sum + e.strip);
        let rounds = loops.iter().flatten().map(|e| e.round).collect();
        let sides = loops.iter().flatten().map(|e| e.edges).collect();
        let edges = |lp: Vec<Carried<T>>| lp.into_iter().map(|e| e.edge).collect();
        OnSphere {
            by: self,
            loops: loops.into_iter().map(edges).collect(),
            held: held.iter().map(|&p| self.held(p)).collect(),
            rounds,
            strips,
            sides,
        }
    }
}

/// **An edge decided a parallel or a meridian**, as the sphere reads it.
struct IsoEdge<T: Real> {
    carried: Carried<T>,
    /// It about its image's own plane's normal ([`IsoFace::by_planes`]).
    by_plane: Carried<T>,
    /// The iso circle itself. What asks which family an edge is of, and at
    /// which latitude, reads this one: it is that exactly, so nothing on the
    /// sphere decides again, in other metres, what the spheroid's decided.
    iso: LoopEdge<T>,
}

/// `edges` with their vertices' stored points stated: where a hand-built
/// loop states none, each edge's own start, since its image's is another
/// point where the edge stands off its spheroid.
fn with_vertices<T: Decide>(edges: &[LoopEdge<T>]) -> Vec<LoopEdge<T>> {
    if edges.iter().all(|e| e.vertex_points().is_some()) {
        return edges.to_vec();
    }
    let tag = |i: usize| u32::try_from(i % edges.len()).unwrap_or(u32::MAX);
    let tagged = edges.iter().enumerate().map(|(i, e)| LoopEdge {
        start: tag(i),
        end: tag(i + 1),
        ..e.clone()
    });
    let starts = edges.iter().map(LoopEdge::traversal_start).collect();
    state_vertex_points(tagged.collect(), starts).unwrap_or_else(|edges| edges)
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
    /// Each edge's circle over `a`, in order over every loop.
    rounds: Vec<Round<T>>,
    /// The strips between its edges and what is read for them, over `a²`
    /// ([`Stretch::slack`]).
    strips: T,
    /// Each strip's two sides, in the edges' order.
    sides: Vec<Strip<T>>,
}

/// The straight pieces that close a face's loops on the sphere
/// ([`super::SphereLoop::gaps`]) in the spheroid's area
/// ([`IsoFace::over_the_poles`]).
struct Joins<T> {
    /// `∫ω` along them, each in its traversal's direction.
    sum: T,
    /// Their length over `a`, at most.
    length: T,
}

impl<T: Decide> Stretch<T> {
    /// **A join's share of the area's sum, and its length** over `a`. One
    /// from `p` to `q` reads the form at its middle, `G(s)·(r × (q −
    /// p))·k/|r|²` with `r` the middle's offset from the centre
    /// ([`over_the_axis`]). The form's rate
    /// over the sphere is at most `4·|κ − 1|`: `√(1 − s²)·(2|G| + |s·G′|)`,
    /// where `|G| ≤ |κ − 1|` and `√(1 − s²)·|G′| ≤ 2·|κ − 1|`. So what is
    /// left out is at most that times the join's length squared.
    ///
    /// With `r` the middle, `v` the join and `θ` the form, `R = ∫(θ(r + λv) −
    /// θ(r))·v dλ` over `|λ| ≤ ½`. So `R` moves by at most the form's rate
    /// times `|v|` for each of `r` and `v`, twice it for `r`; by `2·|v|`
    /// times the form's own rate in the ratio, which is at most one, for
    /// that; and the axis's turn is the join's own, the other way. Each is
    /// doubled for the middle's being inside the sphere. The form has no
    /// other number in it.
    fn join(self, whole: T, (p, q): (Point3<T>, Point3<T>)) -> (T, T) {
        let (k, a, ratio) = (self.axis.get(), self.radius.get(), self.ratio());
        let rate = T::from_f64(4.0) * (ratio - T::one()).abs();
        let along = (q - p) / a;
        let r = (p - self.center) / a + along * T::from_f64(0.5);
        let square = r.norm_squared();
        let sin = r.dot(k) / square.sqrt();
        let cos_sq = r.cross(k).norm_squared() / square;
        let long = along.norm_squared();
        let read = over_the_axis(ratio, whole, sin, cos_sq) * r.cross(along).dot(k) / square;
        let length = long.sqrt();
        let left = (rate * long).left_out(|| {
            let (four, slope) = (T::from_f64(4.0), rate * length);
            RestsOn::at_most(four * slope, [along.x, along.y, along.z, r.x, r.y, r.z])
                .and(RestsOn::at_most(T::integer(8) * slope, [k.x, k.y, k.z]))
                .and(RestsOn::at_most(four * length, [ratio]))
        });
        (read + left, length)
    }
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
    fn side(&self, band: Band) -> Result<MaterialSign, PropsError> {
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

    /// The joins, read ([`Stretch::join`]).
    fn joins(&self, region: &super::SphereRegion<T>) -> Joins<T> {
        let whole = whole_mean(self.by.ratio());
        let none = Joins {
            sum: T::zero(),
            length: T::zero(),
        };
        region.gaps.iter().fold(none, |joins, &gap| {
            let (sum, length) = self.by.join(whole, gap);
            Joins {
                sum: joins.sum + sum,
                length: joins.length + length,
            }
        })
    }

    /// What the edges' strips move the face's measures by
    /// ([`Stretch::slack`]).
    fn slack(&self) -> Slack<T> {
        let anchor = loops_anchor(&self.loops()).map(|a| a.lever + a.offset);
        self.by
            .slack(self.strips, &self.sides, anchor.unwrap_or(self.by.center))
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

    /// **What a face is asked before it is measured**: that it has a width,
    /// and that no two of its edges meet. `region` is the face that the loops
    /// bound on the sphere, and `rectangle` its two latitudes where it is an
    /// iso rectangle.
    fn held_apart(
        &self,
        region: &super::SphereRegion<T>,
        rectangle: Option<[UnitLevel<T>; 2]>,
        band: Band,
    ) -> Result<(), PropsError> {
        let by = self.by;
        // The face's width from below: its sphere face's, whose area
        // shrinks on an oblate spheroid by at least the element's stretch
        // at the mean of its sines, the element being convex in the sine
        // there, and whose boundary only shortens; a prolate one shrinks no
        // length. The mean is the middle one on a rectangle, and off it the
        // normal's mean along the axis, which the loops' vector area is, to
        // a sign that the element does not read. The
        // width is not read off the area: at `Sym` that is a form too
        // long to decide where a box leaves the width open.
        let mean = match rectangle {
            Some([lo, hi]) => (lo.0 + hi.0) * T::from_f64(0.5),
            None => region.vector_area.dot(by.axis.get()) / region.area,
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
        // No budget is held here, so what this reads is charged to none.
        self.edges_apart(band, &mut 0)
    }

    /// **The face's area by the form over its edges**
    /// ([`IsoFace::over_the_poles`]): `M`, `whole`, times the sphere face's
    /// less `sum`, `∫ω` over the edges and the joins, with what the edges'
    /// strips move it by.
    fn area_less(
        &self,
        region: &super::SphereRegion<T>,
        (whole, sum): (T, T),
        slack: &Slack<T>,
        sense: crate::FaceSense,
    ) -> T {
        whole * region.area - self.by.radius.get().powi(2) * sense.signed(sum) + slack.area
    }
}

/// What a face's flux about the world origin is past its flux about its
/// anchor.
fn about_the_origin<T: Decide>(loops: &[&[LoopEdge<T>]]) -> Result<T, PropsError> {
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let vector_area = loops_vector_area(loops, anchor.lever)?;
    Ok(anchor.from(Point3::origin()).dot(vector_area))
}

/// **A number at a scalar that certifies for a face whose edges have no
/// closed form**: there is none here, and the closed form's refusal is the
/// answer. It is the certified quadrature's to give.
struct Uncertified(PropsError);

impl<T: Real> geom_core::CertifyHalf<T> for Uncertified {
    type Record = ();
    type Finding = PropsError;

    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half (geom-core README DL5.3): the
    // clause on CertifyHalf::run, which makes a half no function at a dual; reads no bracket
    fn run(self) -> Result<(), PropsError>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        Err(self.0)
    }
}

/// **The flux about the world origin and the area of a spheroid's face**
/// where no certified quadrature is held (the module docs), `by` its
/// `surface`'s stretch.
pub(super) fn face<T: Decide>(
    by: Stretch<T>,
    surface: &geom::Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    sense: crate::FaceSense,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    match by.face(loops, held, band) {
        Ok(face) => face.measure(loops, sense, band),
        Err(unread) if reads_by_quadrature(surface, loops.iter().copied().flatten(), band) => {
            T::certified(Uncertified(unread))?;
            rule::face(by, surface, loops, held, sense, band)
        }
        Err(unread) => Err(unread),
    }
}

/// **A face of parallels and meridians on its sphere**: what the closed form
/// reads.
pub(super) struct IsoFace<T: Real> {
    on: OnSphere<T>,
    /// The same face, each edge about its image's own plane's normal. An
    /// enclosure of that is the narrower one, and of an edge that leans in
    /// the band the sphere may refuse it. So it decides nothing, and is met
    /// where it answers.
    by_planes: OnSphere<T>,
    /// Its edges as iso circles ([`IsoEdge::iso`]), over every loop.
    iso: Vec<LoopEdge<T>>,
}

impl<T: Decide> IsoFace<T> {
    /// [`OnSphere::gauss`].
    pub(super) fn gauss(&self, band: Band) -> Result<Vec<SphereLoop<T>>, PropsError> {
        self.on.gauss(band)
    }

    /// Each edge's iso family, in loop order, over every loop, where every
    /// rim is at one of the extremes ([`super::iso_rectangle_sides`]).
    pub(super) fn iso_sides(&self, band: Band) -> Result<Vec<IsoFamily>, PropsError> {
        let b = self.boundary(band)?;
        linear_rims_at_extremes(&b, band)?;
        Ok(b.sides)
    }

    /// [`super::require_one_chart_branch`] over every loop.
    pub(super) fn one_chart_branch(&self, band: Band) -> Result<(), PropsError> {
        sphere_one_chart_branch(
            self.on.by.center,
            self.on.by.radius.get(),
            self.on.arm(),
            self.on.by.axis.get(),
            &self.iso,
            "a spheroid meridian arc whose stored span contains a pole, the chart \
             singularity: the azimuth this edge holds constant jumps by π there",
            band,
        )
    }

    fn boundary(&self, band: Band) -> Result<super::LinearBoundary<T, UnitLevel<T>>, PropsError> {
        let (center, radius) = (self.on.by.center, self.on.by.radius.get());
        let metre = self.on.by.metre();
        sphere_boundary(
            center,
            radius,
            metre,
            self.on.arm(),
            self.on.by.axis,
            &self.iso,
            band,
        )
    }

    /// **The face's area over its sphere's `a²`, off its edges.** With
    /// `w(s)` the area element's stretch at the sine `s`, `W(s) = ∫₀ˢ w` and
    /// `M = W(1)`, the form `(W(s) − M·s) dφ` is smooth over the whole
    /// sphere, being zero at both poles, and what `w − M` integrates to over
    /// the face is less its integral along the boundary. It is zero along a
    /// meridian, and along a parallel the turn times [`off_the_chord`]. So
    /// the area is `M` times the sphere face's, less the sum over the
    /// parallels and over the joins that close the loops, as the sphere's
    /// own area closes them.
    fn over_the_poles(
        &self,
        on: &OnSphere<T>,
        b: &super::LinearBoundary<T, UnitLevel<T>>,
        region: &super::SphereRegion<T>,
        slack: &Slack<T>,
        sense: crate::FaceSense,
    ) -> T {
        let ratio = self.on.by.ratio();
        let whole = whole_mean(ratio);
        let parallels = self
            .iso
            .iter()
            .zip(&b.sides)
            .filter(|&(_, side)| *side == IsoFamily::V)
            .map(|(e, _)| e.t1 - e.t0);
        let joins = on.joins(region).sum;
        let sum = parallels.zip(&b.rims).fold(joins, |sum, (turn, rim)| {
            let turn = match rim.d_u_sign {
                NonzeroSign::Positive => turn,
                NonzeroSign::Negative => -turn,
            };
            sum + turn * off_the_chord(ratio, whole, rim.level)
        });
        on.area_less(region, (whole, sum), slack, sense)
    }

    /// **The face's two extreme latitudes, where it is an iso rectangle on
    /// the side its bit says**, and `None` where it is not. A rim whose
    /// interior is above it bounds the face from below, and one whose
    /// interior is below it from above.
    ///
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
        let (a, c) = (self.on.by.radius.get(), self.on.by.polar);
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

    /// **The face's flux about the world origin and its area** (the module
    /// docs), `loops` its own.
    pub(super) fn measure(
        &self,
        loops: &[&[LoopEdge<T>]],
        sense: crate::FaceSense,
        band: Band,
    ) -> Result<FaceContribution<T>, PropsError> {
        let region = self.on.region(sense, band)?;
        let b = iso_or_unbuilt(self.boundary(band))?;
        // The sum over the edges is right for every face, so one whose
        // latitudes are in the band of a rectangle's takes it.
        let rectangle = match self.latitudes(&b, sense, band) {
            Err(PropsError::Escalated { .. }) => None,
            read => read?,
        };
        self.on.held_apart(&region, rectangle, band)?;
        let about = about_the_origin(loops)?;
        let of = |on: &OnSphere<T>, region: &super::SphereRegion<T>| {
            let [bulk, area] = self.read_by(on, region, &b, rectangle, sense);
            [about + bulk, area]
        };
        let [flux, area] = of(&self.on, &region);
        // Read at every scalar, as `poles` is below: it mints names.
        let second = self.by_planes.region(sense, band).ok();
        let second = second.map_or([flux, area], |region| of(&self.by_planes, &region));
        let flux = T::meet_readings(flux, || second[0]);
        let area = T::meet_readings(area, || second[1]);
        // A closed form reads each edge as the iso circle it is at the
        // parameters' values, and not beside them.
        let mut refused = None;
        let [flux, area] = T::read_exactly([flux, area], || {
            let by = self.on.by;
            let read = by.sections(loops).and_then(|sections| {
                let on = OnSphere {
                    held: self.on.held.clone(),
                    ..by.on_sphere(sections, &[])
                };
                let [bulk, area] = on.by_the_rule(&on.region(sense, band)?, sense);
                Ok([about + bulk, area])
            });
            read.unwrap_or_else(|e| {
                refused = Some(e);
                [flux, area]
            })
        });
        refused.map_or(Ok(FaceContribution { flux, area }), Err)
    }

    /// The face's flux about its anchor and its area, by the edges that `on`
    /// reads and the region that they bound.
    fn read_by(
        &self,
        on: &OnSphere<T>,
        region: &super::SphereRegion<T>,
        b: &super::LinearBoundary<T, UnitLevel<T>>,
        rectangle: Option<[UnitLevel<T>; 2]>,
        sense: crate::FaceSense,
    ) -> [T; 2] {
        let by = on.by;
        let slack = on.slack();
        // Read at every scalar, though only one that meets uses it on a
        // rectangle: it mints a name at a symbolic one.
        let poles = self.over_the_poles(on, b, region, &slack, sense);
        let area = match rectangle {
            Some([lo, hi]) => {
                // A join moves a side of the rectangle over at most half a
                // turn's length or a parallel's whole one, and the mean
                // reads what that takes in at another latitude's element.
                let aside = T::tau() * on.joins(region).length;
                let parts = (by.ratio() - T::one()).abs() * by.radius.get().powi(2);
                let mean = mean_stretch(by.ratio(), lo, hi);
                // A dual reads its rates by the rule and not here
                // ([`Self::measure`]), so none is bounded: these are every
                // number of the spheroid, of its joins and of the two
                // latitudes.
                let unread = || {
                    let (c, k) = (by.center, by.axis.get());
                    let own = [c.x, c.y, c.z, k.x, k.y, k.z, by.radius.get(), by.polar];
                    let rests = RestsOn::unbounded(own).and(RestsOn::unbounded([lo.0, hi.0]));
                    region.gaps.iter().fold(rests, |rests, (p, q)| {
                        rests.and(RestsOn::unbounded([p.x, p.y, p.z, q.x, q.y, q.z]))
                    })
                };
                // Each holds the face with the edges' slack and not before
                // it: a side that leans is in the one by its own circle's
                // area, and in the other by its parallel's form.
                let one = region.area * mean + (parts * aside).left_out(unread) + slack.area;
                T::meet_readings(one, || poles)
            }
            None => poles,
        };
        [by.ratio() * region.shape_term + slack.flux, area]
    }
}

/// The mean of the area element's stretch from the latitude of this sine
/// and squared cosine up to the north pole. It reads no cosine, whose rate
/// is not finite at a pole.
pub(in crate::props) fn mean_to_the_pole<T: Real>(ratio: T, sin: T, cos_sq: T) -> T {
    let one = T::one();
    let rise = (one - sin).powi(2);
    mean_of(
        ratio,
        [area_stretch_sq(ratio, sin, cos_sq), one],
        rise,
        sin,
        rise + cos_sq,
    )
}

/// `M`, the mean of the area element's stretch over the whole surface.
pub(in crate::props) fn whole_mean<T: Real>(ratio: T) -> T {
    mean_to_the_pole(ratio, T::zero(), T::one())
}

/// **`G = (W(s) − M·s)/(1 − s²)`** at the latitude of this sine and squared
/// cosine ([`IsoFace::over_the_poles`]), `whole` being `M`. It is `(M −
/// m(s))/(1 + s)`, `m` the mean of `w` from there to the north pole, and odd,
/// so `−G(−s)` too. Both are one smooth function of `s` over the whole
/// sphere. Each is read on its own side of the equator, where nothing near
/// a pole is differenced but the two means, and either has its slope there.
fn over_the_axis<T: Real>(ratio: T, whole: T, sin: T, cos_sq: T) -> T {
    let north = |s: T| (whole - mean_to_the_pole(ratio, s, cos_sq)) / (T::one() + s);
    sin.select_le_zero(-north(-sin), north(sin))
}

/// `W(s) − M·s` at a latitude ([`over_the_axis`]).
fn off_the_chord<T: Real>(ratio: T, whole: T, at: UnitLevel<T>) -> T {
    let cos_sq = at.1.powi(2);
    cos_sq * over_the_axis(ratio, whole, at.0, cos_sq)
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
    let square = |l: UnitLevel<T>| area_stretch_sq(ratio, l.0, l.1.powi(2));
    let rise = (hi.0 - lo.0).powi(2);
    mean_of(
        ratio,
        [square(lo), square(hi)],
        rise,
        ratio.powi(2) * lo.1 * hi.1 + lo.0 * hi.0,
        rise + (hi.1 - lo.1).powi(2),
    )
}

/// [`mean_stretch`] from its two latitudes' `w²`, the square of their sines'
/// difference, the product `dot` of the two points `p = (κ cos v, s)` of
/// length `w`, and the squared `chord` between the latitudes.
fn mean_of<T: Real>(ratio: T, [sq0, sq1]: [T; 2], rise: T, dot: T, chord: T) -> T {
    let (one, two) = (T::one(), T::from_f64(2.0));
    let (w0, w1) = (sq0.sqrt(), sq1.sqrt());
    let sum_sq = (w0 + w1).powi(2);
    let x = (one - ratio) * (one + ratio) * rise / sum_sq;
    // `(1 − x)·M²`, as two terms that are never negative: `2(w₀w₁ + p₀·p₁)`,
    // and `κ²` times the squared chord.
    let rest = two * (w0 * w1 + dot).max(T::zero()) + ratio.powi(2) * chord;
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
    // The tail is `Σ xⁿ/(2n + 3)` from `n` = `TERMS`, whose slope is under
    // half `Σ xⁿ⁻¹`. It has no other number in it.
    let left = left.left_out(|| {
        let slope = small.abs().powi(i32::from(TERMS) - 1) / (two * (one - small.abs()));
        RestsOn::at_most(slope, [small])
    });
    let b = at + by * (series + left);
    (sq0 + sq1 + rest / two + two * ratio.powi(2) * x * b) / (two * (w0 + w1))
}
