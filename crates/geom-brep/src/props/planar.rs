//! **A plane face's flux and area, read through its record**
//! (`[geom-brep.face-anchored.plane]`, `.strip`): the closed form at every
//! scalar ([`planar_face_about`]), and the boundary sums it is made of
//! ([`PlaneRecord`]), which `topo`'s polygon and curved-rim readings take
//! a segment and an edge at a time.
//!
//! A face is the part of its plane inside the feet of its stored boundary,
//! and the strip of segments from each foot to its boundary point. With
//! `N` the record's stored normal (either sense, of any length whose square
//! neither overflows nor underflows), `l` a point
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

use geom::{Conic, Curve3, NurbsCurve3};
use geom_core::spline::SpanLocate;
use geom_core::{Point3, Real, Vec3};

use super::loop_area::{arc_segment_term, nurbs_gauss, planar_spline_rules};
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

/// A boundary point as a term reads it: its offset from the lever, and its
/// height `h` over the plane, times `|N|`.
type Placed<T> = (Vec3<T>, T);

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

    /// The lever's height over the plane, times `|N|`.
    #[must_use]
    pub fn offset(&self) -> T {
        self.offset
    }

    /// A point `p` of the boundary as stored.
    fn placed(&self, p: Point3<T>) -> Placed<T> {
        self.read(p - self.lever)
    }

    /// The point `a` off the lever.
    fn read(&self, a: Vec3<T>) -> Placed<T> {
        (a, self.offset + a.dot(self.normal))
    }

    /// **The segment from `a` to `b`**, each an offset from the lever with
    /// its height: `h` is linear along it and `dω` constant. It is levered
    /// at its start, `a × (b − a)`, where a chord between points a face's
    /// size apart is `a × b` (see [`Self::polygon`]): a closure's ends may be one
    /// point, and then this is an exact zero at a point scalar.
    fn segment(&self, (a, h_a): Placed<T>, (b, h_b): Placed<T>) -> BoundarySums<T> {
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

    /// The sums over the closed polygon through `ring`. Each segment's
    /// `(x − l) × dx` is `a × b`, one rounding less than `a × (b − a)`.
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
        let (along, ends) = self.along(e)?;
        Ok(along.plus(self.closing(e, ends)))
    }

    /// The part of [`Self::edge`] that joins an edge's carrier to its
    /// vertices, for a lane that reads the carrier by a rule of its own.
    #[must_use]
    pub fn closure(&self, e: &LoopEdge<T>) -> BoundarySums<T> {
        let carrier = e.carrier_carried(self.lever);
        self.closing(e, [e.t0, e.t1].map(|t| self.on(&carrier, t)))
    }

    /// The point at `t` of a carrier carried to the lever.
    fn on(&self, carrier: &Curve3<T>, t: T) -> Placed<T> {
        self.read(carrier.eval(t) - Point3::origin())
    }

    /// The segments that join the vertices of `e` to its carrier's ends,
    /// the ends in the carrier's own direction, each segment levered at its
    /// vertex.
    fn closing(&self, e: &LoopEdge<T>, [c0, c1]: [Placed<T>; 2]) -> BoundarySums<T> {
        let Some((v_start, v_end)) = e.vertex_points() else {
            return BoundarySums::zero();
        };
        let (start, end) = if e.forward { (c0, c1) } else { (c1, c0) };
        self.segment(self.placed(v_start), start)
            .plus(self.segment(self.placed(v_end), end).reversed())
    }

    /// The sums along the carrier of `e` as traversed, and the carrier's
    /// ends in its own direction. The carrier is carried to the lever before
    /// it is evaluated, so each point is rounded once, at the face's size.
    fn along(&self, e: &LoopEdge<T>) -> Result<(BoundarySums<T>, [Placed<T>; 2]), PropsError> {
        let carrier = e.carrier_carried(self.lever);
        let [a, b] = [e.t0, e.t1].map(|t| self.on(&carrier, t));
        let sums = match &carrier {
            Curve3::Line(_) => self.swept(a.0.cross(b.0), a.1 + b.1),
            Curve3::Circle(arc) => self.arc(arc, e, a, b),
            Curve3::Ellipse(arc) => self.arc(arc, e, a, b),
            Curve3::Nurbs(curve) => self.spline(curve, e.t0, e.t1)?,
            // No closed form ([`super::loop_vector_area`]): the quadrature
            // lane reads a spiric, and a periodic cubic on its clamped view.
            Curve3::Spiric { .. } | Curve3::Periodic(_) => return Err(PropsError::Unimplemented),
        };
        let sums = if e.forward { sums } else { sums.reversed() };
        Ok((sums, [a, b]))
    }

    /// **The conic arc of `e` from `a` to `b`, along its parameter.** With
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
    ///   `∫(1 − cos φ)² = 2(Δ − sin Δ) − (2Δ − sin 2Δ)/4`, no term of which
    ///   rounds at more than a short arc's own size.
    ///
    /// The last two vanish with the arc's tilt off the plane.
    fn arc(
        &self,
        conic: &dyn Conic<T>,
        e: &LoopEdge<T>,
        (a, h_a): Placed<T>,
        (b, _): Placed<T>,
    ) -> BoundarySums<T> {
        let n = self.normal;
        let (axis, span, y1) = (conic.axis(), e.t1 - e.t0, b - a);
        let (semi_a, semi_b) = conic.semi_axes();
        let areal = semi_a * semi_b;
        let half = T::from_f64(0.5);
        let bulge = arc_segment_term(axis, areal, span);
        let chord = a.cross(y1);
        let twice_area = chord + bulge;
        // `N × g = N(N·a) − a(N·N)`.
        let across = n * n.dot(a) - a * n.dot(n);
        let turned = (n.dot(y1) * n.dot(chord) + across.dot(bulge)) * half;
        // `N·f` and `N·f′`: zero for an arc in the plane.
        let (first, second) = conic.semi_diameters();
        let (first, second) = (first.dot(n), second.dot(n));
        let (s0, c0) = e.t0.sin_cos();
        let (out, ahead) = (first * c0 + second * s0, second * c0 - first * s0);
        let two = T::from_f64(2.0);
        let less_cos = (span * half).sin().powi(2) * two;
        let squared = span.less_sin() * two - (span * two).less_sin() * T::from_f64(0.25);
        let curved = areal * n.dot(axis) * (ahead * less_cos.powi(2) * half - out * squared);
        BoundarySums {
            twice_area,
            strip: h_a * n.dot(twice_area) + turned + curved,
        }
    }

    /// A non-rational spline carried to the lever, over `[t0, t1]`: `h dω`
    /// is a polynomial of degree `3k − 1` on each knot span, which the fixed
    /// rule integrates exactly ([`planar_spline_rules`]), and the vector
    /// area's integrand with it. The rule's constants are enclosed at the
    /// interval scalar, so the sums are too.
    fn spline(&self, curve: &NurbsCurve3<T>, t0: T, t1: T) -> Result<BoundarySums<T>, PropsError> {
        let [x, y, z, strip] = planar_spline_rules(curve)?.sum(curve, |rule| {
            let step = |sums: BoundarySums<T>, p, d, w| {
                let (a, h) = self.read(p - Point3::origin());
                let twice_area = a.cross(d) * w;
                sums.plus(BoundarySums {
                    twice_area,
                    strip: twice_area.dot(self.normal) * h,
                })
            };
            match nurbs_gauss((curve, t0, t1), rule, BoundarySums::zero(), step) {
                Ok(BoundarySums { twice_area, strip }) => {
                    [twice_area.x, twice_area.y, twice_area.z, strip]
                }
                Err(poison) => [poison; 4],
            }
        });
        Ok(BoundarySums {
            twice_area: Vec3::new(x, y, z),
            strip,
        })
    }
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
/// ([`super::face_anchor`]), carried there before it is evaluated, and
/// closed through its vertices, so its terms are the face's own size
/// wherever the body sits.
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
/// [`PropsError::Unimplemented`] on a rational `Nurbs` or a spiric carrier,
/// which the certified lane reads instead ([`super::rational_rim`],
/// [`super::spiric`]), and on a periodic one, which is read on its clamped
/// view; [`PropsError::QuadratureUnsupported`] on a non-rational spline
/// past degree 5. The others integrate exactly by a per-span Gauss rule
/// (the reachable at-rest case is a stage-1-promoted plane keeping its
/// parsed spline boundary carriers).
pub fn planar_face_about<T: SpanLocate>(
    origin: Point3<T>,
    normal: Vec3<T>,
    loops: &[Vec<LoopEdge<T>>],
    about: Point3<T>,
) -> Result<FaceContribution<T>, PropsError> {
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let record = PlaneRecord::read_from(origin, normal, anchor.lever);
    let mut sums = BoundarySums::zero();
    for e in loops.iter().flatten() {
        sums = sums.plus(record.edge(e)?);
    }
    Ok(record.face(sums, about))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows {
    use std::sync::Arc;

    use super::super::loop_vector_area;
    use super::*;
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Dual64, Dual64x4, TangentSlot};

    /// What moves in one slot: each weight, the first control point, and the
    /// interval's end, at these rates.
    type Rates = ([f64; 3], [f64; 3], f64);

    /// A spline edge of degree `k` on two spans whose weights are all `2`,
    /// with `at(value, rates)` standing for each number.
    fn edge<T: SpanLocate>(k: usize, at: impl Fn(f64, f64) -> T, rates: Rates) -> LoopEdge<T> {
        let (dw, dp, dt) = rates;
        let still = |x: f64| at(x, 0.0);
        let mut knots = vec![0.0; k + 1];
        knots.push(0.4);
        knots.extend(vec![1.0; k + 1]);
        let n = k + 2;
        let control = (0..n).map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let x = i as f64;
            let [dx, dy, dz] = if i == 0 { dp } else { [0.0; 3] };
            Point3::new(
                at(0.7 * x + 0.2, dx),
                at((1.3 * x).sin(), dy),
                at(0.3 * (0.9 * x).cos(), dz),
            )
        });
        let curve = NurbsCurve3::new(
            Knots::from(KnotVector::clamped(knots, k).unwrap()).fixture_at(still),
            control.collect(),
            (0..n).map(|i| at(2.0, dw[i % 3])).collect(),
        )
        .unwrap();
        LoopEdge::hand_built(
            Curve3::Nurbs(Arc::new(curve)),
            still(0.05),
            at(0.93, dt),
            true,
            0,
            1,
        )
    }

    /// The plane an edge is read against, and its point.
    fn record<T: Real>() -> (PlaneRecord<T>, Point3<T>) {
        let at = |[x, y, z]: [f64; 3]| [x, y, z].map(T::from_f64);
        let [x, y, z] = at([0.5, -1.0, 0.25]);
        let lever = Point3::new(x, y, z);
        let [nx, ny, nz] = at([0.2, -0.3, 0.9]);
        let [ox, oy, oz] = at([0.1, 0.4, -0.2]);
        let normal = Vec3::new(nx, ny, nz);
        let record = PlaneRecord::read_from(Point3::new(ox, oy, oz), normal, lever);
        (record, lever)
    }

    /// The vector area and the plane's two sums over `e`, as the rules
    /// read them.
    fn read<T: SpanLocate>(e: &LoopEdge<T>) -> [T; 7] {
        let (record, lever) = record::<T>();
        let a = loop_vector_area(core::slice::from_ref(e), lever).unwrap();
        let sums = record.edge(e).unwrap();
        let t = sums.twice_area;
        [a.x, a.y, a.z, t.x, t.y, t.z, sums.strip]
    }

    /// The same seven at `f64` whatever the weights, by Simpson's rule on
    /// each knot span.
    fn simpson(e: &LoopEdge<f64>) -> [f64; 7] {
        let (record, _) = record::<f64>();
        let Curve3::Nurbs(curve) = &e.carrier else {
            panic!("a spline edge")
        };
        let at = |t: f64| {
            let (p, d) = curve.ders1(t);
            let (a, h) = record.placed(p);
            let twice = a.cross(d);
            let half = twice * 0.5;
            let strip = twice.dot(record.normal) * h;
            [half.x, half.y, half.z, twice.x, twice.y, twice.z, strip]
        };
        let steps = 256_u32;
        let mut sum = [0.0; 7];
        for (lo, hi) in [(e.t0, 0.4), (0.4, e.t1)] {
            let step = (hi - lo) / f64::from(steps);
            for i in 0..=steps {
                let share = match i {
                    0 => 1.0,
                    i if i == steps => 1.0,
                    i if i % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                // Inside the span at its own ends, whose derivative is the
                // span's.
                let t = (lo + step * f64::from(i)).clamp(lo + 1e-14, hi - 1e-14);
                for (sum, x) in sum.iter_mut().zip(at(t)) {
                    *sum += share * step / 3.0 * x;
                }
            }
        }
        sum
    }

    /// **A weight that moves moves a spline edge's area, and its strip
    /// over a plane, as the rational integral does**: at each degree the
    /// rules hold, against a central difference of the rational integral,
    /// with the weights moving, with the points and the interval's end
    /// moving, and with both. Every value is the plain build's, and every
    /// slot is the one-slot build's, bit for bit.
    ///
    /// Red under the value's rule for a moving weight's tangent, which is
    /// short of its degree, and under a rule read again in a slot where no
    /// weight moves.
    #[test]
    fn a_moving_weight_moves_a_spline_edges_sums_as_the_rational_integral() {
        let (dw, dp, dt) = ([0.7, -0.4, 0.9], [0.3, -0.8, 0.5], 0.6);
        let moves: [Rates; 4] = [
            (dw, [0.0; 3], 0.0),
            ([0.0; 3], dp, dt),
            (dw, dp, dt),
            ([0.0; 3], [0.0; 3], 0.0),
        ];
        for k in 1..=5 {
            let plain = read(&edge(k, |x, _| x, moves[3]));
            let mut many = [[0.0; 7]; 4];
            for (slot, &rates) in moves.iter().enumerate() {
                let got = read(&edge(k, Dual64::new, rates));
                let h = 1e-4;
                let along = |s: f64| simpson(&edge(k, |x, d| x + s * d, rates));
                let (up, down) = (along(h), along(-h));
                for i in 0..7 {
                    assert_eq!(
                        got[i].value.to_bits(),
                        plain[i].to_bits(),
                        "degree {k}, {i}"
                    );
                    let rate = (up[i] - down[i]) / (2.0 * h);
                    assert!(
                        (got[i].deriv - rate).abs() < 2e-7,
                        "degree {k}, move {slot}, sum {i}: {} against {rate}",
                        got[i].deriv
                    );
                    many[slot][i] = got[i].deriv;
                }
            }
            // The four moves in one build: a number's slots are its rates in
            // each, read off four builds of that number.
            let rates = |f: fn(&Rates) -> f64| moves.each_ref().map(f);
            let four = |x: f64, d: [f64; 4]| {
                let mut sum = Dual64x4::still(x);
                for (slot, d) in d.into_iter().enumerate() {
                    let unit = Dual64x4::seeded(0.0, TangentSlot(slot)).unwrap();
                    sum = sum + unit * Dual64x4::still(d);
                }
                sum
            };
            let w = [rates(|m| m.0[0]), rates(|m| m.0[1]), rates(|m| m.0[2])];
            let p = [rates(|m| m.1[0]), rates(|m| m.1[1]), rates(|m| m.1[2])];
            let t = rates(|m| m.2);
            // Each rate a mark that names the row its slots are read from.
            let marked = ([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 7.0);
            let built = edge(
                k,
                |x, mark: f64| {
                    four(
                        x,
                        match mark {
                            1.0 => w[0],
                            2.0 => w[1],
                            3.0 => w[2],
                            4.0 => p[0],
                            5.0 => p[1],
                            6.0 => p[2],
                            7.0 => t,
                            _ => [0.0; 4],
                        },
                    )
                },
                marked,
            );
            for (i, got) in read(&built).into_iter().enumerate() {
                assert_eq!(got.value.to_bits(), plain[i].to_bits());
                for (slot, one) in many.iter().enumerate() {
                    let here = got.slot(TangentSlot(slot)).unwrap();
                    assert!(
                        here.to_bits() == one[i].to_bits() || (here == 0.0 && one[i] == 0.0),
                        "degree {k}, slot {slot}, sum {i}: {here} against {}",
                        one[i]
                    );
                }
            }
        }
    }
}
