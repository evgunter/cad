//! **The seam of two bands at a turn** ([`Seam`]): where the bands of two
//! requested edges of one plane face meet, whatever the two rims are.
//!
//! On the shared face each band's trim is its rim moved in, and one depth
//! below the face both bands have moved back out by one offset `w`: a
//! ball's `r·sin θ` at the depth `r(1 − cos θ)`, a chamfer's in proportion
//! to the depth. So over the face the seam is the curve along which the
//! two rims' offsets agree: a line between two lines, which is the mitre
//! plane's trace, a parabola between a line and a circle, and between two
//! circles an ellipse or a hyperbola, or a line where they have one radius
//! and their offsets grow alike. This module states it at an offset
//! ([`Seam::end`]); two lines keep the closed forms of their mitre plane
//! (`battery::turn_reading`).
//!
//! **Where the rims' offsets cross.** Of two coplanar curves, the crossing
//! nearest the turn's vertex as the offset runs back from the rims
//! themselves. Its height over the line through the foot (of the circle's
//! centre on the line, or of one centre toward the other) is the root of a
//! product of factors each of them a length affine in the offset
//! ([`Seam::overlaps`]). So the crossing is there all the way exactly where
//! every factor is positive at both ends, and at the rims it is the vertex.

use geom::{Curve3, NurbsCurve3};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Bounds, Decide, Point3, Real, Share, Vec3};

use super::arms::TrimShape;

/// One rim of the shared face, by its band's trim there and how the band
/// moves back out from it.
#[derive(Clone, Copy, Debug)]
pub enum SeamRim<T: Real> {
    /// A straight rim: a point of its trim, the trim's unit direction and
    /// the unit direction out toward the rim.
    Line {
        /// A point of the trim.
        origin: Point3<T>,
        /// The trim's direction.
        dir: Vec3<T>,
        /// Out toward the rim, square to `dir` in the face.
        out: Vec3<T>,
    },
    /// A circular rim: its centre in the face, its trim's radius, and
    /// `±1`, whether the band moves out as its radius grows or shrinks.
    Circle {
        /// The centre, in the face's plane.
        center: Point3<T>,
        /// The trim's radius.
        radius: T,
        /// The radius's growth with the offset.
        out: T,
    },
}

/// **Where a band ends at its other trim**: how far out from its trim on
/// the shared face, and how deep below it.
#[derive(Clone, Copy, Debug)]
pub struct SeamEnd<T: Real> {
    /// The offset.
    pub out: T,
    /// The depth.
    pub depth: T,
}

/// **The two bands' common section**.
#[derive(Clone, Copy, Debug)]
pub enum SeamProfile<T: Real> {
    /// The rolling ball of this radius.
    Ball(T),
    /// The chamfer's straight section.
    Straight,
}

/// **The seam of two bands** (module docs).
#[derive(Clone, Copy, Debug)]
pub struct Seam<T: Real> {
    /// The two rims, in the turn's edge order.
    pub rims: [SeamRim<T>; 2],
    /// Where each band ends.
    pub ends: [SeamEnd<T>; 2],
    /// The bands' common section.
    pub profile: SeamProfile<T>,
    /// The unit normal of the shared face toward the bands' other trims.
    pub down: Vec3<T>,
    /// The turn's vertex, which picks the crossing.
    vertex: Point3<T>,
}

impl<T: Real> SeamRim<T> {
    /// The rim of a band from its trims on the shared face and on the
    /// other, `down` the shared face's normal toward the other: the rim,
    /// where the band ends. `None` for a trim of another shape than its
    /// fellow's.
    pub(super) fn of(
        shared: &TrimShape<T>,
        other: &TrimShape<T>,
        down: Vec3<T>,
    ) -> Option<(Self, SeamEnd<T>)> {
        match (*shared, *other) {
            (TrimShape::Line(a), TrimShape::Line(b)) => {
                let step = a.offset(b.origin);
                let depth = step.dot(down);
                let flat = step - down * depth;
                let (out, reach) = flat.direction_and_length();
                Some((
                    Self::Line {
                        origin: a.origin,
                        dir: a.dir.get(),
                        out,
                    },
                    SeamEnd { out: reach, depth },
                ))
            }
            (
                TrimShape::Circle {
                    frame: fa,
                    radius: ra,
                },
                TrimShape::Circle {
                    frame: fb,
                    radius: rb,
                },
            ) => {
                let depth = (fb.origin() - fa.origin()).dot(down);
                Some((
                    Self::Circle {
                        center: fa.origin(),
                        radius: ra,
                        // copysign-mint: asked — which way a band moves out from its trim; the census
                        // renders no such atom on its documents, none of which rounds this corner
                        out: T::one().copysign(rb - ra),
                    },
                    SeamEnd {
                        out: (rb - ra).abs(),
                        depth,
                    },
                ))
            }
            _ => None,
        }
    }

    /// The rim's own unit tangent at `p`, a point of it, of either sense.
    pub(super) fn tangent(&self, p: Point3<T>, down: Vec3<T>) -> Vec3<T> {
        match *self {
            Self::Line { dir, .. } => dir,
            Self::Circle { center, .. } => down.cross(p - center).normalize(),
        }
    }
}

/// **The crossing of two rims' offsets, over one line of the face**: the
/// point `foot + along·a + across·√((ρ − a)(ρ + a))` for a circle of radius
/// `ρ` about `foot` and the other rim crossing `along` square at `a`: the
/// line itself, or the two circles' common chord. `ρ` and `a` are affine
/// in the offset, so `less = ρ − a` and `more = ρ + a` are.
pub(super) struct Crossing<T: Real> {
    foot: Point3<T>,
    along: Vec3<T>,
    across: Vec3<T>,
    pub(super) less: T,
    pub(super) more: T,
}

impl<T: Real> Crossing<T> {
    fn point(&self) -> Point3<T> {
        let a = (self.more - self.less) / T::from_f64(2.0);
        self.foot + self.along * a + self.across * (self.less * self.more).sqrt()
    }

    /// Both points the two carriers cross at, `None` of which is read where
    /// they certainly do not; two that touch, or may, are read at the touch.
    pub(super) fn both(&self) -> [Point3<T>; 2] {
        let a = (self.more - self.less) / T::from_f64(2.0);
        let zero = T::zero();
        let h = (self.less.max(zero) * self.more.max(zero)).sqrt();
        let on = self.foot + self.along * a;
        [on + self.across * h, on - self.across * h]
    }
}

/// **Where the first rim's offset at `w[0]` crosses the second's at `w[1]`**,
/// in the plane square to `down`, on the side of `vertex`; `None` for two
/// lines.
pub(super) fn crossing<T: Real>(
    rims: [SeamRim<T>; 2],
    w: [T; 2],
    down: Vec3<T>,
    vertex: Point3<T>,
) -> Option<Crossing<T>> {
    let two = T::from_f64(2.0);
    let sided = |foot: Point3<T>, across: Vec3<T>| {
        // copysign-mint: asked — the vertex's side of the line of centres; the census renders no
        // such atom on its documents, none of which rounds this corner
        across * T::one().copysign((vertex - foot).dot(across))
    };
    match rims {
        [SeamRim::Circle { .. }, SeamRim::Line { .. }] => {
            crossing([rims[1], rims[0]], [w[1], w[0]], down, vertex)
        }
        [
            SeamRim::Line { origin, dir, out },
            SeamRim::Circle {
                center,
                radius,
                out: grows,
            },
        ] => {
            let height = (origin - center).dot(out) + w[0];
            let rho = radius + grows * w[1];
            Some(Crossing {
                foot: center,
                along: out,
                across: sided(center, dir),
                less: rho - height,
                more: rho + height,
            })
        }
        [
            SeamRim::Circle {
                center: c1,
                radius: r1,
                out: g1,
            },
            SeamRim::Circle {
                center: c2,
                radius: r2,
                out: g2,
            },
        ] => {
            let (r1, r2) = (r1 + g1 * w[0], r2 + g2 * w[1]);
            let (along, d) = (c2 - c1).direction_and_length();
            Some(Crossing {
                foot: c1,
                along,
                across: sided(c1, down.cross(along)),
                less: (r1 + r2 - d) * (d - r1 + r2) / (two * d),
                more: (d + r1 - r2) * (d + r1 + r2) / (two * d),
            })
        }
        [SeamRim::Line { .. }, SeamRim::Line { .. }] => None,
    }
}

/// [`crossing`]'s point, two lines' too.
pub(super) fn crossing_point<T: Real>(
    rims: [SeamRim<T>; 2],
    w: [T; 2],
    down: Vec3<T>,
    vertex: Point3<T>,
) -> Point3<T> {
    match (crossing(rims, w, down, vertex), rims) {
        (
            None,
            [
                SeamRim::Line {
                    origin: o1,
                    dir: d1,
                    out: n1,
                },
                SeamRim::Line {
                    origin: o2,
                    out: n2,
                    ..
                },
            ],
        ) => {
            let (o1, o2) = (o1 + n1 * w[0], o2 + n2 * w[1]);
            o1 + d1 * ((o2 - o1).dot(n2) / d1.dot(n2))
        }
        (Some(c), _) => c.point(),
        (None, _) => unreachable!("only two lines have no crossing over a circle's centre"),
    }
}

impl<T: Real> Seam<T> {
    /// The seam of `rims` about `vertex`.
    pub(super) fn new(
        rims: [SeamRim<T>; 2],
        ends: [SeamEnd<T>; 2],
        profile: SeamProfile<T>,
        down: Vec3<T>,
        vertex: Point3<T>,
    ) -> Self {
        Self {
            rims,
            ends,
            profile,
            down,
            vertex,
        }
    }

    /// The rims' crossing at the offset `w`, on the vertex's side; `None`
    /// for two lines.
    fn crossing(&self, w: T) -> Option<Crossing<T>> {
        crossing(self.rims, [w; 2], self.down, self.vertex)
    }

    /// Where the two rims' offsets at `w` cross, in the shared face.
    fn over(&self, w: T) -> Point3<T> {
        crossing_point(self.rims, [w; 2], self.down, self.vertex)
    }

    /// **The factors whose signs say the rims' offsets cross at `w`**
    /// (module docs), each a length affine in `w` with its rate in it, which
    /// is a whole number: a circle past a line on either side, and of two
    /// circles that they reach each other and that neither holds the other.
    /// Two lines cross at every offset.
    pub(super) fn overlaps(&self, w: T) -> Vec<(T, T)> {
        match self.rims {
            [
                SeamRim::Circle {
                    center: c1,
                    radius: r1,
                    out: g1,
                },
                SeamRim::Circle {
                    center: c2,
                    radius: r2,
                    out: g2,
                },
            ] => {
                let (r1, r2) = (r1 + g1 * w, r2 + g2 * w);
                let d = (c2 - c1).norm();
                vec![
                    (r1 + r2 - d, g1 + g2),
                    (d + r1 - r2, g1 - g2),
                    (d - r1 + r2, g2 - g1),
                ]
            }
            [SeamRim::Line { .. }, SeamRim::Circle { out, .. }]
            | [SeamRim::Circle { out, .. }, SeamRim::Line { .. }] => self
                .crossing(w)
                .map(|c| vec![(c.less, out - T::one()), (c.more, out + T::one())])
                .unwrap_or_default(),
            [SeamRim::Line { .. }, SeamRim::Line { .. }] => Vec::new(),
        }
    }

    /// Where the bands' trims on the shared face cross: the seam's start.
    pub(super) fn start(&self) -> Point3<T> {
        self.over(T::zero())
    }

    /// **How far over the shared face from the vertex the seam goes**, a
    /// bound from above.
    ///
    /// Along the line through a crossing's foot the crossing moves with the
    /// offset, so no farther there than at the trims. Its height over that
    /// line is `√(less·more)`, each factor between its two ends' or, for two
    /// circles, a product of lengths that are; so the height stays between
    /// the roots of the least two and of the greatest two. Between two lines
    /// the seam is straight, and ends at the trims' crossing.
    pub(super) fn past(&self) -> T {
        let ends = (self.crossing(T::zero()), self.crossing(self.ends[0].out));
        let (Some(trims), Some(rims)) = ends else {
            return (self.start() - self.vertex).norm();
        };
        let along = |c: &Crossing<T>| (c.more - c.less) / T::from_f64(2.0);
        let height = (rims.less * rims.more).sqrt();
        let low = (trims.less.min(rims.less) * trims.more.min(rims.more)).sqrt();
        let high = (trims.less.max(rims.less) * trims.more.max(rims.more)).sqrt();
        let rise = (high - height).max(height - low);
        let run = along(&trims) - along(&rims);
        (run.powi(2) + rise.powi(2)).sqrt()
    }

    /// The seam's point where a band ending at `end` stops.
    pub(super) fn end(&self, end: SeamEnd<T>) -> Point3<T> {
        self.over(end.out) + self.down * end.depth
    }
}

/// How many points a ball's seam is fitted through, tried in order.
// work-bound: construction — a fit through more points is another carrier; past the last the corner
// refuses as `SeamUnread`
const SEAM_POINTS: [usize; 5] = [16, 32, 64, 128, 256];
/// The fit's degree.
// work-bound: unspendable — no loop: a degree
const SEAM_DEGREE: usize = 5;
/// Each knot's share of the one before it toward the shared face, where the
/// certificate's boxes have to shrink with the distance from the point the
/// two bands touch at. No share leaves none unread: of 104 fillets at
/// corners of every angle, at `ε` 1e-6 and at 1e-9, this one refuses 24 and
/// 5, ¾ refuses 19 and 5, and 0.9 refuses 18 and 8.
const SEAM_GRADE: f64 = 0.85;
/// How many such knots, down to a hundred-millionth of the seam.
// work-bound: construction — more knots split the same curve further toward its start
const SEAM_GRADES: i32 = 113;
/// How finely the points' spacing is picked ([`Seam::crowd`]).
const CROWD_STEPS: f64 = 268_435_456.0;
/// The share of the band's zero that the fit may miss the seam by, read
/// between its points.
const SEAM_SHARE: f64 = 0.125;

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a bracket is
// read only to pick a carrier's weight and its fit's points, which the certificate then holds
impl<T: Decide + Bounds> Seam<T> {
    /// **The chamfers' seam to `end`, as the conic it is**: in the frame of
    /// [`Crossing`] the points `(less, more, √(less·more))` of a conic, whose
    /// quadratic form over the square roots at the two ends is
    /// `(p², q², pq)`, `p` and `q` linear. An affine function of the offset
    /// is one combination of `less` and `more`, the constant one among them,
    /// so the same form carries the weight, the offset and the depth.
    fn conic(&self, end: SeamEnd<T>) -> Option<NurbsCurve3<T>> {
        let (a, b) = (self.crossing(T::zero())?, self.crossing(end.out)?);
        let half = T::from_f64(0.5);
        let (pa, qa, pb, qb) = (a.less.sqrt(), a.more.sqrt(), b.less.sqrt(), b.more.sqrt());
        // `f(less, more)` at the middle, off its values at the two ends.
        let det = a.less * b.more - b.less * a.more;
        let middle = |fa: T, fb: T| {
            ((fa * b.more - fb * a.more) * (pa * pb) + (fb * a.less - fa * b.less) * (qa * qb))
                / det
        };
        let weight = middle(T::one(), T::one());
        // A carrier's weight is a point at every scalar. A parabola's is one
        // by its form, and any other conic's its own where that is a point. Over
        // a box it is picked at the middle, which moves the carrier by the
        // weight's spread, the certificate's to hold.
        let line = self
            .rims
            .iter()
            .any(|rim| matches!(rim, SeamRim::Line { .. }));
        let held = if line {
            T::one()
        } else if certified_lo(weight) == certified_hi(weight) {
            weight
        } else {
            // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — none of the four: a
            // carrier's weight picked at a box's middle
            T::from_f64(geom_core::interval::middle_of(weight))
        };
        let out = middle(T::zero(), end.out);
        let along = (qa * qb - pa * pb) * half;
        let across = (pa * qb + pb * qa) * half;
        let drop = end.depth / end.out;
        let control =
            a.foot + (a.along * along + a.across * across + self.down * (drop * out)) / weight;
        NurbsCurve3::new(
            geom::curves::fit::uniform_averaged_knots::<T>(3, 2).ok()?,
            vec![self.start(), control, self.end(end)],
            vec![T::one(), held, T::one()],
        )
        .ok()
    }

    /// **How the fit's points crowd toward the seam's start**: at the share
    /// `t` the ball stands at `t(t + δ)/(1 + δ)` of its turn. The crossing's
    /// height over its foot is a square root, `√(less·more)`, whose nearest
    /// branch point stands at the ball angle `−β` where the first of the two
    /// would close. So where the bands nearly come apart, the seam bends
    /// within a short stretch of its start, and evenly spaced points pass
    /// over it. In `√(θ + β)` the height is smooth there, and this `δ`
    /// spaces the points evenly in it. `None` where neither closes. It is
    /// picked on the `f64` image and moves the carrier within the band alone.
    fn crowd(&self, r: T, turn: T, end: SeamEnd<T>) -> Option<T> {
        let mid = geom_core::interval::middle_of::<T>;
        let (a, b) = (self.crossing(T::zero())?, self.crossing(end.out)?);
        let (reach, r, turn) = (mid(end.out), mid(r), mid(turn));
        let beta = [(a.less, b.less), (a.more, b.more)]
            .into_iter()
            .map(|(a, b)| (mid(a), mid(b)))
            .filter(|(a, b)| *a > 0.0 && b > a)
            .map(|(a, b)| Real::asin((a / (b - a) * reach / r).min(1.0)))
            .reduce(f64::min)?;
        let near = beta.sqrt();
        let delta = 2.0 * near / ((turn + beta).sqrt() - near);
        delta.is_finite().then(|| {
            // Any nearby spacing serves, so it is a share.
            T::share(Share::of(
                (delta * CROWD_STEPS).round() as u32,
                CROWD_STEPS as u32,
            ))
        })
    }

    /// **The seam's carrier from the shared face to where the bands end**
    /// ([`Self::ends`], one end at a mitre), `None` where none within the
    /// band is found. A chamfer's is its conic ([`Self::conic`]).
    ///
    /// The ball's seam is no curve kind the kernel stores, so it is fitted
    /// through its own points, at even ball angles or crowded toward its
    /// start ([`Self::crowd`]), whichever fits first, which the certificate
    /// then holds to both bands (C2). How many points is chosen on the
    /// `f64` image of the seam and moves the carrier within the band alone.
    /// Its knots are graded toward the shared face, where the two bands
    /// touch and the section crosses itself.
    pub(super) fn carrier(&self, eps: f64) -> Option<Curve3<T>> {
        let end = self.ends[0];
        let SeamProfile::Ball(r) = self.profile else {
            return Some(Curve3::Nurbs(std::sync::Arc::new(self.conic(end)?)));
        };
        // atan2: turn — the ball's angle from the shared face's foot to the other's
        let quarter = (end.out / r).atan2((r - end.depth) / r);
        let crowd = self.crowd(r, quarter, end);
        let point = |t: T, crowded: bool| {
            let share = match crowd {
                Some(crowd) if crowded => t * (t + crowd) / (T::one() + crowd),
                _ => t,
            };
            let theta = quarter * share;
            let (sin, cos) = theta.sin_cos();
            self.over(r * sin) + self.down * (r * (T::one() - cos))
        };
        let tries = SEAM_POINTS
            .into_iter()
            .flat_map(|count| [(count, false), (count, true)]);
        for (count, crowded) in tries {
            let knots = geom::curves::fit::uniform_averaged_knots::<T>(count, SEAM_DEGREE).ok()?;
            let last = T::integer(count - 1);
            let params: Vec<T> = (0..count).map(|i| T::integer(i) / last).collect();
            let rows: Vec<Vec<T>> = params
                .iter()
                .map(|&t| {
                    let p = point(t, crowded);
                    vec![p.x, p.y, p.z]
                })
                .collect();
            let (knots, columns) =
                geom::curves::fit::interpolate_columns_over(&params, knots, &rows).ok()?;
            let control = columns
                .iter()
                .map(|c| match c[..] {
                    [x, y, z] => Some(Point3::new(x, y, z)),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            let weights = vec![T::one(); count];
            let fit = NurbsCurve3::new(knots, control, weights).ok()?;
            let close = (1..count).all(|i| {
                let t = (T::integer(2 * i) - T::one()) / (last * T::from_f64(2.0));
                geom_core::interval::certified_lo(fit.eval(t).distance(point(t, crowded)))
                    <= SEAM_SHARE * eps
            });
            if close {
                let grades: Vec<f64> = (1..=SEAM_GRADES)
                    .map(|k| SEAM_GRADE.powi(k))
                    .rev()
                    .collect();
                return Some(Curve3::Nurbs(std::sync::Arc::new(
                    fit.refine_knots(&grades).ok()?,
                )));
            }
        }
        None
    }
}
