//! **A plane face's flux and area, read through its record**
//! (`[geom-brep.face-anchored.plane]`, `.strip`): the closed form at every
//! scalar ([`planar_face_about`]), and the boundary sums it is made of
//! ([`PlaneRecord`]), which `topo`'s polygon and curved-rim readings take
//! a segment and an edge at a time.
//!
//! A face is the part of its plane inside the feet of its stored boundary,
//! and the strip of segments from each foot to its boundary point. With
//! `N` the record's stored normal (either sense, any length), `l` a point
//! the boundary is read about, `d = (l − o)·N` its height over the plane
//! through the record's origin `o`, and `h(x) = d + (x − l)·N` the height of
//! a boundary point, the flux about `c` is the plane's part and the strip's:
//!
//! ```text
//! ((o − c)·N)(A⃗·N)/(N·N) + ∮ h·(x − c)·(N × dx)/(N·N)
//!   = (l − c)·A⃗ − (d·(A⃗·N) + ∮ h dω)/(N·N),      dω = N·((x − l) × dx)
//! ```
//!
//! and the area is that of the part inside the feet, `|A⃗·N|/|N|`: the strip
//! stands along `N`, so its vector area has no part there. The number
//! depends on no point: `l` and `c` are where it is computed, and a vertex
//! added on an edge's carrier adds nothing to either sum.

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::SpanLocate;
use geom_core::{Point3, Real, Vec3};

use super::loop_area::{arc_segment_term, nurbs_gauss, planar_spline_rule};
use super::{FaceContribution, LoopEdge, PropsError, loops_anchor};

/// A plane face's boundary sums over a run of its boundary, about the
/// point its [`PlaneRecord`] reads it from.
#[derive(Clone, Copy, Debug)]
pub struct BoundarySums<T: Real> {
    /// `∮ (x − l) × dx`, twice the vector area.
    pub twice_area: Vec3<T>,
    /// `∮ h dω`, `dω = N·((x − l) × dx)`: minus `N·N` times the strip's
    /// flux about `l`.
    pub strip: T,
}

impl<T: Real> BoundarySums<T> {
    /// The sums over no boundary.
    #[must_use]
    pub fn zero() -> Self {
        Self {
            twice_area: Vec3::zero(),
            strip: T::zero(),
        }
    }

    /// The sums over both runs.
    #[must_use]
    pub fn plus(self, more: Self) -> Self {
        Self {
            twice_area: self.twice_area + more.twice_area,
            strip: self.strip + more.strip,
        }
    }

    /// The sums over the run traversed the other way.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            twice_area: -self.twice_area,
            strip: -self.strip,
        }
    }
}

/// **A plane record as a face's boundary is read against it**: its stored
/// normal, the point `l` of the face the boundary is read from, and `l`'s
/// height over the plane.
#[derive(Clone, Copy, Debug)]
pub struct PlaneRecord<T: Real> {
    normal: Vec3<T>,
    lever: Point3<T>,
    offset: T,
}

impl<T: Real> PlaneRecord<T> {
    /// The plane through `origin` normal to `normal`, read from `lever`:
    /// its height there is the one quantity read at the origin's distance,
    /// and is read without rounding at that distance
    /// ([`Real::difference_dot`]).
    #[must_use]
    pub fn read_from(origin: Point3<T>, normal: Vec3<T>, lever: Point3<T>) -> Self {
        Self {
            normal,
            lever,
            offset: geom::plane_offset(origin, normal, lever),
        }
    }

    /// The same record and boundary carried by `−by`: the height of the
    /// point read from does not move, so the origin is never rounded at its
    /// distance from `by`.
    #[must_use]
    fn carried(self, by: Point3<T>) -> Self {
        Self {
            lever: Point3::origin() + (self.lever - by),
            ..self
        }
    }

    /// The lever's height over the plane, times `|N|`.
    #[must_use]
    pub fn offset(&self) -> T {
        self.offset
    }

    /// `p` as a term reads it: its offset from the lever, and its height
    /// `h` over the plane.
    fn placed(&self, p: Point3<T>) -> (Vec3<T>, T) {
        let a = p - self.lever;
        (a, self.offset + a.dot(self.normal))
    }

    /// **The segment from `a` to `b`**, offsets from the lever, `twice` its
    /// `(x − l) × dx`: `h` is linear and `dω` constant along it.
    fn segment(&self, (a, h_a): (Vec3<T>, T), (b, h_b): (Vec3<T>, T)) -> BoundarySums<T> {
        // Levered at its start, so a segment of no length adds an exact
        // zero at a point scalar.
        self.swept(a.cross(b - a), h_a + h_b)
    }

    /// A segment whose `(x − l) × dx` is `twice_area`, its ends' heights
    /// summing to `heights`.
    fn swept(&self, twice_area: Vec3<T>, heights: T) -> BoundarySums<T> {
        BoundarySums {
            twice_area,
            strip: twice_area.dot(self.normal) * heights * T::from_f64(0.5),
        }
    }

    /// The sums over the closed polygon through `ring`.
    #[must_use]
    pub fn polygon(&self, ring: &[Point3<T>]) -> BoundarySums<T> {
        let at = |p| self.placed(p);
        let Some(&last) = ring.last() else {
            return BoundarySums::zero();
        };
        let mut from = at(last);
        ring.iter().fold(BoundarySums::zero(), |sums, &p| {
            let to = at(p);
            let sums = sums.plus(self.swept(from.0.cross(to.0), from.1 + to.1));
            from = to;
            sums
        })
    }

    /// The flux about `about` and the area of the face whose boundary sums
    /// to `sums` (module docs).
    #[must_use]
    pub fn face(&self, sums: BoundarySums<T>, about: Point3<T>) -> FaceContribution<T> {
        let va = sums.twice_area * T::from_f64(0.5);
        let along = va.dot(self.normal);
        let nn = self.normal.dot(self.normal);
        FaceContribution {
            flux: (self.lever - about).dot(va) - (self.offset * along + sums.strip) / nn,
            area: along.abs() / nn.sqrt(),
        }
    }
}

impl<T: SpanLocate> PlaneRecord<T> {
    /// **The sums over one traversed edge**: its carrier over its span, and
    /// the segments that join the carrier's ends to its vertices' stored
    /// points (`[geom-brep.face-anchored.closed]`).
    ///
    /// # Errors
    ///
    /// As [`super::loop_vector_area`]: a carrier with no closed form
    /// refuses.
    pub fn edge(&self, e: &LoopEdge<T>) -> Result<BoundarySums<T>, PropsError> {
        self.edge_on(&e.carrier, e, e.vertex_points())
    }

    /// The part of [`Self::edge`] that joins an edge's carrier to its
    /// vertices, for a lane that reads the carrier by a rule of its own.
    #[must_use]
    pub fn closure(&self, e: &LoopEdge<T>) -> BoundarySums<T> {
        match e.closure_path() {
            Some(path) => {
                let [v_start, c_start, c_end, v_end] = path.map(|p| self.placed(p));
                self.closing([v_start, c_start], [c_end, v_end])
            }
            None => BoundarySums::zero(),
        }
    }

    /// The two closing segments, each levered at its vertex.
    fn closing(
        &self,
        [v_start, c_start]: [(Vec3<T>, T); 2],
        [c_end, v_end]: [(Vec3<T>, T); 2],
    ) -> BoundarySums<T> {
        self.segment(v_start, c_start)
            .plus(self.segment(v_end, c_end).reversed())
    }

    /// [`Self::edge`] of `e` with its carrier and its vertices' points
    /// stated beside it, so a caller that carries them carries only them.
    fn edge_on(
        &self,
        carrier: &Curve3<T>,
        e: &LoopEdge<T>,
        vertices: Option<(Point3<T>, Point3<T>)>,
    ) -> Result<BoundarySums<T>, PropsError> {
        let from = |p| self.placed(p);
        let (start, end, along) = match carrier {
            Curve3::Line(_) => {
                let (a, b) = (from(carrier.eval(e.t0)), from(carrier.eval(e.t1)));
                (a, b, self.swept(a.0.cross(b.0), a.1 + b.1))
            }
            Curve3::Circle(_) | Curve3::Ellipse(_) => {
                let Some(conic) = carrier.conic() else {
                    unreachable!("a circle or an ellipse is a conic")
                };
                let (a, b) = (from(carrier.eval(e.t0)), from(carrier.eval(e.t1)));
                let (semi_a, semi_b) = conic.semi_axes();
                let arc = Arc {
                    along: {
                        let (first, second) = conic.semi_diameters();
                        (first.dot(self.normal), second.dot(self.normal))
                    },
                    axis: conic.axis(),
                    areal: semi_a * semi_b,
                    from: e.t0,
                    span: e.t1 - e.t0,
                };
                (a, b, self.arc(a, b.0 - a.0, arc))
            }
            Curve3::Nurbs(curve) => (
                from(carrier.eval(e.t0)),
                from(carrier.eval(e.t1)),
                self.spline(curve, e.t0, e.t1)?,
            ),
            // No closed form ([`super::loop_vector_area`]): the quadrature
            // lane reads a spiric, and a periodic cubic on its clamped view.
            Curve3::Spiric { .. } | Curve3::Periodic(_) => return Err(PropsError::Unimplemented),
        };
        let (start, end, along) = if e.forward {
            (start, end, along)
        } else {
            (end, start, along.reversed())
        };
        Ok(match vertices {
            Some((v_start, v_end)) => {
                along.plus(self.closing([from(v_start), start], [end, from(v_end)]))
            }
            None => along,
        })
    }

    /// **A conic arc from `a` along its parameter, its chord `y1`.** With
    /// `y = x − p₀` the arc's offset from its start, `h = h₀ + N·y` and
    /// `dω = g·dy + N·(y × dy)`, `g = N × a`, so `∮ h dω` is
    ///
    /// ```text
    /// h₀·∫dω + ∫(N·y)(g·dy) + ∫(N·y) N·(y × dy)
    /// ```
    ///
    /// - `∫ y × dy` is the segment the chord cuts off, `B`
    ///   ([`arc_segment_term`]), so the first is `h₀·N·(a × y₁ + B)`;
    /// - the second is `½(N·y₁)(g·y₁) + ½(N × g)·B`, the symmetric part of
    ///   `∫ y ⊗ dy` its ends' and the rest `B`'s;
    /// - about the centre `y = (cos φ − 1)·f + sin φ·f′`, `f` and `f′` the
    ///   start's offset and the rate there, and `y × dy = ab·n̂·(1 − cos φ)dφ`,
    ///   so the third is `ab·(N·n̂)·[(N·f′)(1 − cos Δ)²/2 − (N·f)·∫(1 − cos φ)²]`,
    ///   `∫(1 − cos φ)² = 2(Δ − sin Δ) − (Δ − sin Δ·cos Δ)/2`.
    ///
    /// The last two vanish with the arc's tilt off the plane.
    fn arc(&self, (a, h_a): (Vec3<T>, T), y1: Vec3<T>, arc: Arc<T>) -> BoundarySums<T> {
        let n = self.normal;
        let half = T::from_f64(0.5);
        let bulge = arc_segment_term(arc.axis, arc.areal, arc.span);
        let chord = a.cross(y1);
        let twice_area = chord + bulge;
        // `N × g = N(N·a) − a(N·N)`.
        let across = n * n.dot(a) - a * n.dot(n);
        let turned = (n.dot(y1) * n.dot(chord) + across.dot(bulge)) * half;
        // `N·f` and `N·f′`.
        let ((s0, c0), (big_a, big_b)) = (arc.from.sin_cos(), arc.along);
        let (out, ahead) = (big_a * c0 + big_b * s0, big_b * c0 - big_a * s0);
        let (sin, cos) = arc.span.sin_cos();
        let less_cos = T::one() - cos;
        let squared = arc.span.less_sin() * T::from_f64(2.0) - (arc.span - sin * cos) * half;
        let curved =
            arc.areal * n.dot(arc.axis) * (ahead * less_cos.powi(2) * half - out * squared);
        BoundarySums {
            twice_area,
            strip: h_a * n.dot(twice_area) + turned + curved,
        }
    }

    /// A non-rational spline over `[t0, t1]`: `h dω` is a polynomial of
    /// degree `3k − 1` on each knot span, which the fixed rule
    /// integrates exactly ([`planar_spline_rule`]), and the vector area's
    /// integrand with it.
    fn spline(&self, curve: &NurbsCurve3<T>, t0: T, t1: T) -> Result<BoundarySums<T>, PropsError> {
        let rule = planar_spline_rule(curve)?;
        nurbs_gauss(
            (curve, t0, t1),
            rule,
            BoundarySums::zero(),
            |sums, p, d, w| {
                let (a, h) = self.placed(p);
                let twice_area = a.cross(d) * w;
                sums.plus(BoundarySums {
                    twice_area,
                    strip: twice_area.dot(self.normal) * h,
                })
            },
        )
        .map_or_else(
            |poison| {
                Ok(BoundarySums {
                    twice_area: Vec3::zero().map(|_: T| poison),
                    strip: poison,
                })
            },
            Ok,
        )
    }
}

/// A conic arc as [`PlaneRecord::arc`] reads it, along its parameter.
struct Arc<T: Real> {
    /// `N` along the conjugate semi-diameters at the parameter's zero and
    /// a quarter turn on ([`geom::Conic::semi_diameters`]): zero for an arc
    /// in the plane.
    along: (T, T),
    axis: Vec3<T>,
    /// The semi-axes' product.
    areal: T,
    from: T,
    span: T,
}

/// [`planar_face_about`] about the world origin.
///
/// # Errors
///
/// As [`planar_face_about`].
pub fn planar_face<T: SpanLocate>(
    origin: Point3<T>,
    normal: Vec3<T>,
    loops: &[Vec<LoopEdge<T>>],
) -> Result<FaceContribution<T>, PropsError> {
    planar_face_about(origin, normal, loops, Point3::origin())
}

/// **The flux about `about` and the area of a planar face**, from its loops
/// (outer and rings, all traversed as stored) and its record, the plane
/// through `origin` normal to `normal`, read as the plane inside the feet of
/// its boundary and the strip that joins the two (module docs). The
/// boundary is read from the least corner of its vertices' box
/// ([`super::face_anchor`]), closed through its vertices, and carried by
/// `−about` before it is evaluated, so its terms are the face's own size
/// wherever the body sits; the record's height there is taken from the
/// record as stored, never from an origin carried to `about`.
///
/// `area = |A⃗·N|/|N|` (rings subtract via their stored opposite winding;
/// the loop orientation convention points `A⃗` along the face's outward
/// normal). Over a closed shell the faces and their strips close, so the
/// sum is the volume they enclose, about any point.
///
/// **Sense-invariant by derivation** (M5 S10). This function takes no
/// sense at all — not the bit its curved sibling takes — and
/// deliberately must not: `A⃗` is a boundary integral
/// in the face's STORED traversal order, and the interior-left rule
/// already points it along the *outward* normal, whichever side that
/// is; the record's terms read `N` twice, so either sense of the record
/// gives them. `revert` reverses loops and flips `Face::sense` together;
/// applying the sense here as well would negate the volume twice.
///
/// # Errors
///
/// [`PropsError::DegenerateFace`] where no loop has a point;
/// [`PropsError::Unimplemented`] on a rational `Nurbs` carrier, which
/// the certified lane reads instead ([`super::rational_rim`]); non-rational
/// spline boundaries integrate exactly by a per-span Gauss rule (the
/// reachable at-rest case is a stage-1-promoted plane keeping its parsed
/// spline boundary carriers).
pub fn planar_face_about<T: SpanLocate>(
    origin: Point3<T>,
    normal: Vec3<T>,
    loops: &[Vec<LoopEdge<T>>],
    about: Point3<T>,
) -> Result<FaceContribution<T>, PropsError> {
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let record = PlaneRecord::read_from(origin, normal, anchor.lever).carried(about);
    let shift = |p: Point3<T>| Point3::origin() + (p - about);
    let mut sums = BoundarySums::zero();
    for e in loops.iter().flatten() {
        let vertices = e.vertex_points().map(|(a, b)| (shift(a), shift(b)));
        sums = sums.plus(record.edge_on(&e.carrier_carried(about), e, vertices)?);
    }
    Ok(record.face(sums, Point3::origin()))
}
