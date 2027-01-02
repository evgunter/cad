//! **Why a fitted band is within ε of the described one**
//! ([`super::certify_blend`]'s derivation).
//!
//! The fit is `F(u, v)`, cubic along the band and of one Bézier segment
//! across it: a rational quadratic for a ball, a straight line for a
//! chamfer. The supports have signed distances `f₁`, `f₂`, each less its
//! level, so the described spine is a curve of `f₁ = f₂ = 0`. Every bound
//! below is over one cell of the fit's `u` knots, in outward-rounded
//! interval arithmetic on Bernstein coefficients, and no sample is read
//! as evidence.
//!
//! # The spine found again
//!
//! The description holds no spine and the fit is not trusted for one. So
//! a curve `c(u)` is made from the fit's rows ([`Band::spine_of_feet`] at
//! each Greville abscissa, interpolated on the fit's own knots). It is a
//! guess, and this limb admits it.
//!
//! The gradients of `f₁` and `f₂` at `c` are unit vectors and no
//! polynomials. What is read is a polynomial near each
//! ([`super::support::Level`]), and `nᵢ` is the unit vector along it,
//! within `βᵢ` of `∇fᵢ(c)`: zero but on a cone or a torus. Let
//! `cos θ = n₁·n₂`, and look for a point `s = c + y` of the spine with `y`
//! in the plane of `n₁` and `n₂`. The map `y ↦ (n₁·y, n₂·y)` on that plane
//! has least singular value `√(1 − |cos θ|)`, and the derivative of
//! `(f₁, f₂)` there is within `√(β₁² + β₂²)` of it, so its own is at least
//!
//! `σ = √(1 − |cos θ|) − √(β₁² + β₂²)`.
//!
//! Let `ρ = 2|f(c)|/σ`, let `κᵢ` bound the second derivative of `fᵢ`
//! within `ρ` of `c`, and `K = √(κ₁² + κ₂²)`. Newton's map with the
//! derivative held at `c` then contracts by `q = Kρ/σ` on the ball of
//! radius `ρ`, and where `q ≤ ½` it maps that ball into itself. So it has
//! exactly one fixed point there: one point `s(u)`, continuous in `u`, with
//!
//! `|s − c| ≤ η = |f(c)| / (σ(1 − q))`.
//!
//! `f(c)` is small because its polynomial form is. `ρ` is held to where
//! `fᵢ` is the distance from support `i` itself, smooth, with its foot on
//! it: a cone's formula goes on past its apex, where it is the distance
//! from no point of the nappe. The support's normal at `s` is within
//! `ωᵢ = κᵢη + βᵢ` of `nᵢ`.
//!
//! # A ball's section
//!
//! Let `mᵢ = −sᵢnᵢ` point from the centre to the contacts, `T = m₁ × m₂`,
//! and `N = F_w − c·W`, the section from `c` in homogeneous form. The
//! section meant at `c` is the arc of radius `r` from `m₁` to `m₂`.
//! A point `p = N/W` of the fit has a tilt `t = p·T̂` out of the arc's
//! plane, and `x = |p|² − r²`, both of them polynomials' bounds. In the
//! plane it is `√(r² + x − t²)` from the centre, so off the circle by at
//! most `e = (|x| + t²)/(r + √(r² − |x| − t²))`.
//!
//! *Its ends.* `Aᵢ = Pᵢ − c − r·mᵢ` is where the boundary row stands from
//! the contact that `c` makes. It is a vector, so it sees a row that has
//! slipped along its support, where a distance to the support would let
//! `√(2εr)` of slip through. With `aᵢ ≥ |Aᵢ|`, the row is within
//! `aᵢ + η + rωᵢ` of the described contact curve.
//!
//! *Its whole.* The weights are positive, and in the plane square to `T`
//! the middle control point lies between the two end rows, which are less
//! than half a turn apart. So every point of the section lies in the cone
//! of its end rows, and its direction runs over the whole angle between
//! them as `v` runs from 0 to 1. The end rows stand off the arc's ends by
//! at most the angle whose sine is `aᵢ/r`, a chord of at most
//! `aᵢ√(r/(r − aᵢ))`. So each point of the fit has a point of the arc,
//! and each of the arc one of the fit, within
//! `√(t² + e²) + max aᵢ√(r/(r − aᵢ))`.
//!
//! *From `c` to `s`.* The arc about `s` differs from the arc about `c` by
//! `η` in its centre. A direction of the arc is `λ₁m₁ + λ₂m₂` made unit,
//! with `λ ≥ 0`, whose length before that is at least
//! `(λ₁ + λ₂) cos(θ_m/2)`, `θ_m` the angle between the contacts. So it
//! turns by at most `2 max ωᵢ / cos(θ_m/2)`.
//!
//! The cell's error is the sum of the three. The tilt is charged at first
//! order and not absorbed by a nearby section. That costs little, since
//! `c` is found from the same rows, and it makes the comparison pointwise
//! in `u`, so both directions of the claim follow from the continuity of
//! `s` alone.
//!
//! # A chamfer's section
//!
//! The spine is the edge, at level 0. The foot on support `i` is the
//! point `p` with `fᵢ(p) = 0`, `|p − s| = d` and `(p − s)·T̂(s) = 0`, on
//! its side of the other support. The row `Pᵢ` misses the three by `h`.
//! The gradients of the three are unit vectors: the support's normal `m`,
//! the arm's direction and `T̂`. Let `x`, `y`, `z` bound the inner products
//! of the first and the second, the first and the third, and the second
//! and the third (`m` is read as its polynomial, and charged its `β`).
//! Then their matrix has
//!
//! `σ² ≥ 1 − √(x² + y²) − z`.
//!
//! Its Gram matrix is `1 + A + B`, with `A` the products that `m` is in and
//! `B` the third. `A` takes `(u, v, w)` to `(xv + yw, xu, yu)`, whose norm
//! is at most `√(x² + y²)` times that of `(u, v, w)`, and `B` has norm `z`.
//! At a foot `z` is nothing and the bound is the value itself: it is lost
//! only where `m` lies in the plane of the arm and the edge, where the
//! support runs along the circle that the foot is sought on. A bound that
//! adds `x` to `y` is lost well before that.
//!
//! So the contraction above, with the second derivative
//! `√(κᵢ² + 1/(d − ρ)²)`, gives one solution within `aᵢ = |h|/(σ(1 − q))`
//! of `Pᵢ`.
//!
//! It is the foot meant: with `z` the part of the other support's normal
//! square to `nᵢ`, on the side described, `(p − s)·z > 0` with room for
//! every difference above, and the plane square to the edge crosses the
//! support at distance `d` from `s` once on each side, which is asked in
//! every cell ([`super::support::Support::one_foot_each_side`]). The
//! section and the described segment are both straight, so the fit is
//! within `max aᵢ` of the band and the band of the fit.
//!
//! # Once along the band
//!
//! With `T = n₁ × n₂`, `(s − c)·T(c) = 0`, so
//! `s'·T = c'·T − (s − c)·T'`, and `s'` is a multiple of the spine's
//! tangent, on each cell. Where `|c'·T| > η|T'|`
//! on every cell, with one sign for all of them, `s` runs one way along
//! its branch and never stops. The sign is asked of every cell because
//! `c'` may jump at a triple knot, which a fit may have: there `s` is
//! continuous, and could turn back.
//! Within the first cell, and within the last of a closed fit, the
//! tangent keeps to one side of a fixed plane, so `s` does not return
//! there to a point it has passed. On every other cell `c` stands further
//! than `2η` from its start. So `s` never returns to its start except at
//! the end of a closed fit, and one way along a curve without returning
//! to the start is at most once round it: exactly once for a closed fit.
//! This is what a doubly wound fit fails, whose every section is right.
//!
//! # The branch
//!
//! Along the straight line from a point of `c` to the witness, `τ` long,
//! each `|fᵢ|` grows by at most `τ` and each gradient turns by at most
//! `κᵢτ`, which `σ` is charged beside `βᵢ`. Where the contraction still
//! holds with that much more to absorb, its fixed point goes continuously
//! from `s` to the spine point beside the witness, so the two are on one
//! branch. The witness has to stand beside the stretch that was fitted: the
//! certificate reads no more of the branch than that.
//!
//! # What it does not say
//!
//! That the described band is an embedded surface. Where the ball is
//! larger than the band's own room the band folds, and a fit of it is
//! still a fit. Whether a blend exists is asked before it is described
//! (C8).

use geom::curves::NurbsCurve3;
use geom::curves::fit::interpolate_columns_over;
use geom::{BlendCertificate, BlendForm, NurbsSurface};
use geom_core::Point3;
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo, max_bound, min_bound, norm_sup};
use geom_core::scalar_map::Included;
use geom_core::spline::compose::patch::PatchSpans;
use geom_core::spline::{KnotVector, Knots, TensorCoeffs};

use super::BlendLimb;
use super::spine::Band;
use super::support::{Level, Track};
use crate::offset_fit::{cross_spans, dot_spans};

type Channels = [PatchSpans; 3];

/// What the derivation read of a fit.
pub(super) struct Report {
    /// The cells along the band, by their parameters.
    pub(super) cells: Vec<(f64, f64)>,
    /// Each cell's error: infinite where a limb of it is not proved.
    pub(super) bounds: Vec<f64>,
    /// The first limb not proved.
    pub(super) unproved: Option<BlendLimb>,
    /// The bounds, as a certificate would hold them.
    pub(super) certificate: BlendCertificate,
}

/// Why a fit could not be read at all.
#[derive(Clone, Copy, Debug)]
pub(super) enum Unread {
    /// It has not the shape of a band ([`Net::of`]).
    Shape,
    /// No spine point was found from its two rows at `u`, whose middle is
    /// `at`, or no curve goes through those that were.
    NoSpine { u: f64, at: [f64; 3] },
}

impl Report {
    /// The cells whose bound is over `target`.
    pub(super) fn over(&self, target: f64) -> Vec<(f64, f64)> {
        let bounded = self.cells.iter().zip(&self.bounds);
        bounded
            .filter(|(_, bound)| bound.is_nan() || **bound > target)
            .map(|(cell, _)| *cell)
            .collect()
    }
}

/// One cell's bounds.
pub(super) struct Cell {
    /// `η`.
    spine: f64,
    /// `aᵢ`, and for a ball `aᵢ + η + rωᵢ`.
    pub(super) feet: [f64; 2],
    error: f64,
}

fn point(x: f64) -> Interval {
    Interval::point(x)
}

/// The bound that an enclosure proves from above, `NaN` for none.
fn up(x: Interval) -> f64 {
    certified_hi(x)
}

fn root_of_squares(x: Interval, y: Interval) -> Interval {
    (x.sqr() + y.sqr()).sqrt()
}

fn sup(channels: &Channels, su: usize) -> Interval {
    let [a, b, c] = channels;
    point(PatchSpans::cell_norm_sup([a, b, c], su, 0))
}

fn inf(channels: &Channels, su: usize) -> Interval {
    let [a, b, c] = channels;
    point(PatchSpans::cell_norm_inf([a, b, c], su, 0))
}

fn mag(channel: &PatchSpans, su: usize) -> Interval {
    point(channel.cell_hull(su, 0).mag())
}

fn lo(channel: &PatchSpans, su: usize) -> f64 {
    certified_lo(channel.cell_hull(su, 0))
}

fn minus(a: &Channels, b: &Channels) -> Channels {
    core::array::from_fn(|c| a[c].sub(&b[c]))
}

/// **The contraction** (module docs): with the derivative's least
/// singular value `sigma`, the residual `miss` and the second derivative
/// `turning(ρ)` within `ρ`, how far the one zero nearby stands from the
/// base point, at most `room`. Each premise is read as holding, so that an
/// enclosure that proves nothing (`NaN`) refuses.
/// `None` where the contraction is not proved.
pub(super) fn contraction(
    sigma: Interval,
    miss: Interval,
    room: Interval,
    turning: impl Fn(Interval) -> Interval,
) -> Option<Interval> {
    let near = point(up(miss * point(2.0) / sigma));
    let holds = certified_lo(sigma) > 0.0 && certified_hi(near - room) <= 0.0;
    if !holds {
        return None;
    }
    let q = turning(near) * near / sigma;
    let contracts = certified_hi(q) <= 0.5;
    if !contracts {
        return None;
    }
    let eta = point(up(miss / (sigma * (Interval::one() - q))));
    eta.is_certified().then_some(eta)
}

/// The Greville abscissae of a cubic's knots.
pub(super) fn greville(ku: &KnotVector) -> Vec<f64> {
    let knots = ku.knots();
    (0..ku.control_count())
        .map(|j| (knots[j + 1] + knots[j + 2] + knots[j + 3]) / 3.0)
        .collect()
}

/// The spline on `ku` that takes `values` at the `greville` abscissae, along
/// the whole width of the band: refused where there is none.
pub(super) fn spline_through(ku: &KnotVector, greville: &[f64], values: &[f64]) -> PatchSpans {
    let rows: Vec<Vec<f64>> = values.iter().map(|v| vec![*v]).collect();
    let coeffs: Vec<Interval> = interpolate_columns_over(greville, Knots::from(ku.clone()), &rows)
        .map(|(_, net)| net.iter().map(|c| point(c[0])).collect())
        .unwrap_or_default();
    PatchSpans::along_u(ku, &coeffs, &[], &[0.0, 1.0])
}

/// The curve `c`, on the fit's own knots, and its points at their
/// `greville` abscissae.
fn spine_again(
    band: &Band,
    fit: &NurbsSurface<f64>,
    ku: &KnotVector,
    greville: &[f64],
    closes: bool,
) -> Result<(NurbsCurve3<f64>, Vec<Point3<f64>>), Unread> {
    let feet = |u: f64| [fit.eval(u, 0.0), fit.eval(u, 1.0)];
    let unfound = |u: f64| {
        let [a, b] = feet(u);
        Unread::NoSpine {
            u,
            at: a.mid(b).to_array(),
        }
    };
    let mut points = greville
        .iter()
        .map(|&u| band.spine_of_feet(feet(u)).ok_or_else(|| unfound(u)))
        .collect::<Result<Vec<_>, _>>()?;
    if closes {
        let first = points[0];
        if let Some(last) = points.last_mut() {
            *last = first;
        }
    }
    let rows: Vec<_> = points.iter().map(|c| c.to_array().to_vec()).collect();
    let (_, net) = interpolate_columns_over(greville, Knots::from(ku.clone()), &rows)
        .map_err(|_| unfound(0.0))?;
    let control: Vec<_> = net.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect();
    let unit = vec![1.0; control.len()];
    let c = NurbsCurve3::new(ku.clone(), control, unit).map_err(|_| unfound(0.0))?;
    Ok((c, points))
}

/// The spine's reading, cell by cell.
pub(super) struct Spine {
    pub(super) levels: [Level; 2],
    /// `T`, a positive multiple of `m₁ × m₂` for a ball.
    tangent: Channels,
    /// `n₁·n₂`, times the lengths of the two normals held.
    along: PatchSpans,
}

/// A cell of the spine limb.
pub(super) struct SpineCell {
    /// `η`.
    pub(super) eta: Interval,
    /// `ωᵢ`.
    pub(super) turns: [Interval; 2],
    /// `n₁·n₂`, of the unit normals held.
    cos: Interval,
}

impl Spine {
    /// The reading along the curve `centre`.
    pub(super) fn along(band: &Band, centre: &Track<'_>) -> Self {
        let sign = point(match band.form {
            BlendForm::Ball => band.signs[0] * band.signs[1],
            BlendForm::Chamfer => 1.0,
        });
        let levels = [0, 1].map(|i| band.supports[i].level(centre, point(band.levels[i])));
        Self {
            tangent: cross_spans(&levels[0].normal, &levels[1].normal).map(|x| x.scale(sign)),
            along: dot_spans(&levels[0].normal, &levels[1].normal),
            levels,
        }
    }

    /// The room the contraction looks in over cell `su`: well inside where
    /// both distances are smooth and both feet are on their supports.
    fn room(&self, band: &Band, su: usize) -> Interval {
        let mut room = band.length;
        for d in self.levels.iter().filter_map(|l| l.size(su)) {
            room = min_bound(room, certified_lo(d));
        }
        point(room) / point(4.0)
    }

    fn cos(&self, su: usize) -> Interval {
        let lengths = self.levels[0].length(su) * self.levels[1].length(su);
        self.along.cell_hull(su, 0) / lengths
    }

    /// The contraction on cell `su`, at a point up to `away` from `c`.
    pub(super) fn cell(&self, band: &Band, su: usize, away: Interval) -> Option<SpineCell> {
        let room = self.room(band, su);
        let turning = |i: usize, reach: Interval| self.levels[i].turning(su, reach + away);
        let miss = [0, 1].map(|i| point(self.levels[i].miss(su)) + away);
        let cos = self.cos(su);
        let off = [0, 1].map(|i| self.levels[i].swing(su, away));
        let sigma = (Interval::one() - point(cos.mag())).sqrt() - root_of_squares(off[0], off[1]);
        let eta = contraction(sigma, root_of_squares(miss[0], miss[1]), room, |reach| {
            root_of_squares(turning(0, reach), turning(1, reach))
        })?;
        Some(SpineCell {
            eta,
            turns: [0, 1].map(|i| self.levels[i].swing(su, eta)),
            cos,
        })
    }
}

/// The derivation (module docs). The error is a refusal to read the fit
/// at all; a limb not proved is the report's.
pub(super) fn measure(band: &Band, fit: &NurbsSurface<f64>) -> Result<Report, Unread> {
    let net = Net::of(band, fit).ok_or(Unread::Shape)?;
    let (ku, kv) = net.knots();
    let (count, across) = (ku.control_count(), kv.control_count());
    let weight = |j: usize| (0..count).map(move |i| fit.weights()[i * across + j]);
    let first = &fit.control()[..across];
    let last = &fit.control()[(count - 1) * across..];
    let closes = first.iter().zip(last).all(|(a, b)| a.equals_exactly(*b))
        && (0..across).all(|j| weight(j).next() == weight(j).next_back());

    let from = net.from;
    let greville = greville(ku);
    let (c, points) = spine_again(band, fit, ku, &greville, closes)?;
    let through = |values: &[f64]| spline_through(ku, &greville, values);
    let track = |channels: Channels, points: Vec<Point3<f64>>| Track {
        channels,
        from,
        points,
        through: &through,
    };
    let centre = track(net.curve(c.control(), &vec![1.0; count]), points);
    let ends = [(0, 0.0), (across - 1, 1.0)].map(|(j, v)| {
        let points = greville.iter().map(|u| fit.eval(*u, v)).collect();
        track(net.row(j), points)
    });

    let spine = Spine::along(band, &centre);
    let centre = centre.channels;
    let section = match band.form {
        BlendForm::Ball => {
            let ends = ends.map(|row| row.channels);
            Section::Ball(Box::new(ball_section(band, &net, &spine, &centre, &ends)))
        }
        BlendForm::Chamfer => Section::Chamfer(Box::new(
            [0, 1].map(|i| foot_reading(band, i, &spine, &centre, &ends[i])),
        )),
    };

    let breaks = centre[0].breaks().0.to_vec();
    let cells: Vec<(f64, f64)> = breaks.windows(2).map(|w| (w[0], w[1])).collect();
    let mut unproved = None;
    let mut missed = |limb| {
        unproved.get_or_insert(limb);
    };
    let mut read: Vec<Option<(SpineCell, Cell)>> = Vec::with_capacity(cells.len());
    for su in 0..cells.len() {
        let Some(s) = spine.cell(band, su, Interval::zero()) else {
            missed(BlendLimb::Spine);
            read.push(None);
            continue;
        };
        let cell = match &section {
            Section::Ball(b) => b.cell(band, &spine, &s, su),
            Section::Chamfer(feet) => chamfer_cell(band, &spine, &s, feet, su),
        };
        match cell {
            Ok(cell) => read.push(Some((s, cell))),
            Err(limb) => {
                missed(limb);
                read.push(None);
            }
        }
    }
    if read.iter().all(Option::is_some) {
        let start = c.control()[0].to_array();
        let start = core::array::from_fn(|k| point(start[k]) - point(from.to_array()[k]));
        let etas: Vec<Interval> = read.iter().flatten().map(|(s, _)| s.eta).collect();
        if !goes_once(&spine, &centre, &read, &etas, start, closes) {
            missed(BlendLimb::Turn);
        }
        if !on_the_witness_branch(band, &spine, &c, &cells) {
            missed(BlendLimb::Branch);
        }
    }

    let bounds: Vec<f64> = read
        .iter()
        .map(|r| r.as_ref().map_or(f64::INFINITY, |(_, c)| c.error))
        .collect();
    let over = |f: &dyn Fn(&Cell) -> f64| {
        read.iter().fold(0.0, |m, r| {
            max_bound(m, r.as_ref().map_or(f64::INFINITY, |(_, c)| f(c)))
        })
    };
    #[allow(clippy::cast_possible_truncation)]
    let certificate = BlendCertificate {
        form: band.form,
        length: band.length,
        cells: cells.len() as u32,
        spine_sup: over(&|c| c.spine),
        feet_sup: [over(&|c| c.feet[0]), over(&|c| c.feet[1])],
        hull_sup: over(&|c| c.error),
    };
    Ok(Report {
        cells,
        bounds,
        unproved,
        certificate,
    })
}

enum Section {
    Ball(Box<BallSection>),
    Chamfer(Box<[FootReading; 2]>),
}

/// A ball's section, in polynomials (module docs).
struct BallSection {
    /// `N·N − r²W²`.
    off_circle: PatchSpans,
    /// `N·T`.
    tilt: PatchSpans,
    weight: PatchSpans,
    /// `Aᵢ`.
    ends: [Channels; 2],
    /// The three that put the middle control point between the end rows:
    /// each a triple product along `T` that has to be positive.
    between: [PatchSpans; 3],
}

/// The fit in polynomials, each coordinate from the exact point `from`,
/// which is near the band.
struct Net<'a> {
    fit: &'a NurbsSurface<f64>,
    from: Point3<f64>,
}

impl<'a> Net<'a> {
    /// `fit`, where it has the shape of a fitted band: the degrees, the
    /// unit chart, the unit end weights, and the middle ones that its form
    /// has.
    fn of(band: &Band, fit: &'a NurbsSurface<f64>) -> Option<Self> {
        let from = *fit.control().first()?;
        let net = Self { fit, from };
        let (ku, kv) = net.knots();
        let across = match band.form {
            BlendForm::Ball => 3,
            BlendForm::Chamfer => 2,
        };
        let joined = ku.interior_knots().all(|(_, m)| m <= ku.degree());
        let one_segment = kv.degree() + 1 == across && kv.control_count() == across;
        let unit = ku.domain() == (0.0, 1.0) && kv.domain() == (0.0, 1.0);
        let ends = fit
            .weights()
            .chunks(across)
            .all(|w| w[0] == 1.0 && w[across - 1] == 1.0);
        (ku.degree() == 3 && joined && one_segment && unit && ends).then_some(net)
    }

    /// The fit's knots along the band and across it.
    fn knots(&self) -> (&'a KnotVector, &'a KnotVector) {
        (
            self.fit.knots_u_f64_interim(),
            self.fit.knots_v_f64_interim(),
        )
    }

    /// `p`'s offset from [`Self::from`] in coordinate `c`.
    fn off(&self, p: Point3<f64>, c: usize) -> Interval {
        point(p.to_array()[c]) - point(self.from.to_array()[c])
    }

    fn along(&self, coeffs: &[Interval]) -> PatchSpans {
        PatchSpans::along_u(self.knots().0, coeffs, &[], &[0.0, 1.0])
    }

    /// The homogeneous coordinates of a curve on the fit's `u` knots.
    fn curve(&self, control: &[Point3<f64>], weights: &[f64]) -> Channels {
        core::array::from_fn(|c| {
            let coeffs: Vec<_> = control
                .iter()
                .zip(weights)
                .map(|(p, w)| point(*w) * self.off(*p, c))
                .collect();
            self.along(&coeffs)
        })
    }

    /// The weights of the fit's row `j`.
    fn weights(&self, j: usize) -> Vec<f64> {
        let across = self.knots().1.control_count();
        let held = self.fit.weights().iter().skip(j).step_by(across);
        held.copied().collect()
    }

    /// The fit's row `j`.
    fn row(&self, j: usize) -> Channels {
        let across = self.knots().1.control_count();
        let held: Vec<_> = self
            .fit
            .control()
            .iter()
            .skip(j)
            .step_by(across)
            .copied()
            .collect();
        self.curve(&held, &self.weights(j))
    }

    /// A tensor channel, its coefficient given for each control point.
    fn tensor(&self, f: impl Fn(usize) -> Interval) -> PatchSpans {
        let (ku, kv) = self.knots();
        let across = kv.control_count();
        PatchSpans::decompose(
            &TensorCoeffs::from_fn(ku, kv, |i, j| f(i * across + j)),
            &[],
            &[],
        )
    }
}

fn ball_section(
    band: &Band,
    net: &Net<'_>,
    spine: &Spine,
    centre: &Channels,
    ends: &[Channels; 2],
) -> BallSection {
    let w = |k: usize| point(net.fit.weights()[k]);
    let weight = net.tensor(w);
    let n: Channels = core::array::from_fn(|c| {
        net.tensor(|k| w(k) * net.off(net.fit.control()[k], c))
            .sub(&centre[c].mul(&weight))
    });
    let middle = net.row(1);
    let middle_weight: Vec<_> = net.weights(1).into_iter().map(point).collect();
    let middle_weight = net.along(&middle_weight);
    let r = point(band.length);
    let arms = [minus(&ends[0], centre), minus(&ends[1], centre)];
    let mid: Channels = core::array::from_fn(|c| middle[c].sub(&centre[c].mul(&middle_weight)));
    let triple = |a: &Channels, b: &Channels| dot_spans(&cross_spans(a, b), &spine.tangent);
    BallSection {
        off_circle: dot_spans(&n, &n).sub(&weight.mul(&weight).scale(r.sqr())),
        tilt: dot_spans(&n, &spine.tangent),
        weight,
        between: [
            triple(&arms[0], &mid),
            triple(&mid, &arms[1]),
            triple(&arms[0], &arms[1]),
        ],
        // Pᵢ − c + sᵢr·nᵢ, with the normal as held.
        ends: [0, 1].map(|i| {
            core::array::from_fn(|c| {
                arms[i][c].add(&spine.levels[i].normal[c].scale(point(band.levels[i])))
            })
        }),
    }
}

impl BallSection {
    fn cell(
        &self,
        band: &Band,
        spine: &Spine,
        s: &SpineCell,
        su: usize,
    ) -> Result<Cell, BlendLimb> {
        let one = Interval::one();
        let r = point(band.length);
        let light = lo(&self.weight, su);
        let covers = light > 0.0 && self.between.iter().all(|b| lo(b, su) > 0.0);
        if !covers {
            return Err(BlendLimb::Cover);
        }
        let light = point(light);
        let tilt = mag(&self.tilt, su) / (inf(&spine.tangent, su) * light);
        let x = mag(&self.off_circle, su) / light.sqr() + tilt.sqr();
        let radial = x / (r + (r.sqr() - x).sqrt());
        // The normal as held stands off the unit one by its slack.
        let a = [0, 1].map(|i| sup(&self.ends[i], su) + r * spine.levels[i].slack(su));
        let past = a.map(|a| a * (r / (r - a)).sqrt());
        let wide = {
            let cos = s.cos * point(band.signs[0] * band.signs[1]);
            ((one + cos) / point(2.0)).sqrt()
        };
        let turn = point(max_bound(up(s.turns[0]), up(s.turns[1])));
        let moved = s.eta + point(2.0) * r * turn / wide;
        let feet = [0, 1].map(|i| up(a[i] + s.eta + r * s.turns[i]));
        let error =
            up(root_of_squares(tilt, radial) + point(max_bound(up(past[0]), up(past[1]))) + moved);
        let error = max_bound(error, max_bound(feet[0], feet[1]));
        // An operation with no answer (a section off its circle by more
        // than the radius) proves no bound.
        let proved = |x: f64| if x.is_nan() { f64::INFINITY } else { x };
        Ok(Cell {
            spine: up(s.eta),
            feet: feet.map(proved),
            error: proved(error),
        })
    }
}

/// A chamfer's boundary row on support `i`, in polynomials (module docs).
pub(super) struct FootReading {
    /// The support itself, along the row.
    on: Level,
    /// `|P − c|² − d²`.
    off_length: PatchSpans,
    /// `(P − c)·T`.
    off_plane: PatchSpans,
    /// `n(P)·(P − c)`.
    lean: PatchSpans,
    /// `n(P)·T`.
    skew: PatchSpans,
    /// `(P − c)·z`, `z` with the lengths of the normals held.
    toward: PatchSpans,
}

pub(super) fn foot_reading(
    band: &Band,
    i: usize,
    spine: &Spine,
    centre: &Channels,
    row: &Track<'_>,
) -> FootReading {
    let on = band.supports[i].level(row, Interval::zero());
    let arm = minus(&row.channels, centre);
    let (n, o) = (&spine.levels[i].normal, &spine.levels[1 - i].normal);
    // o(n·n) − n(o·n), the part of `o` square to `n`, times |n|².
    let nn = dot_spans(n, n);
    let part: Channels = core::array::from_fn(|c| o[c].mul(&nn).sub(&n[c].mul(&spine.along)));
    FootReading {
        off_length: {
            let d = point(band.length);
            let a = dot_spans(&arm, &arm);
            a.sub(&a.constant(d.sqr()))
        },
        off_plane: dot_spans(&arm, &spine.tangent),
        lean: dot_spans(&on.normal, &arm),
        skew: dot_spans(&on.normal, &spine.tangent),
        toward: dot_spans(&arm, &part).scale(point(band.signs[1 - i])),
        on,
    }
}

pub(super) fn chamfer_cell(
    band: &Band,
    spine: &Spine,
    s: &SpineCell,
    feet: &[FootReading; 2],
    su: usize,
) -> Result<Cell, BlendLimb> {
    let one = Interval::one();
    let two = point(2.0);
    let d = point(band.length);
    let square = inf(&spine.tangent, su);
    // The two unit normals' cross product turns by the sum of their
    // turns, and its direction by twice that over its length.
    let sine = (one - point(s.cos.mag()).sqr()).sqrt();
    let swing = two * (s.turns[0] + s.turns[1]) / sine;
    let mut rows = [Interval::zero(); 2];
    for (i, foot) in feet.iter().enumerate() {
        let axis = spine.levels[i].off_axis(su) - s.eta;
        if !band.supports[i].one_foot_each_side(axis, band.length) {
            return Err(BlendLimb::Feet);
        }
        let off_length = mag(&foot.off_length, su);
        let off_length = off_length / (d + (d.sqr() - off_length).sqrt());
        let (short, long) = (d - off_length - s.eta, d + off_length + s.eta);
        let out_of_plane = mag(&foot.off_plane, su) / square + long * swing;
        let miss = [point(foot.on.miss(su)), off_length + s.eta, out_of_plane];
        let miss = root_of_squares(root_of_squares(miss[0], miss[1]), miss[2]);
        // The three gradients' inner products, at the row and about `s`.
        let lean = foot.on.component(su, &foot.lean, d - off_length) + two * s.eta / short;
        let skew = foot.on.component(su, &foot.skew, square) + swing;
        let across = out_of_plane / short;
        let sigma = (one - root_of_squares(lean, skew) - across).sqrt();
        let room = d / point(4.0);
        let a = contraction(sigma, miss, room, |reach| {
            root_of_squares(foot.on.turning(su, reach), one / (short - reach))
        })
        .ok_or(BlendLimb::Feet)?;
        let (n, o) = (spine.levels[i].length(su), spine.levels[1 - i].length(su));
        let toward = point(lo(&foot.toward, su)) / (n.sqr() * o);
        let clear = toward - a - s.eta - two * long * (s.turns[0] + s.turns[1]);
        let on_its_side = certified_lo(clear) > 0.0;
        if !on_its_side {
            return Err(BlendLimb::Cover);
        }
        rows[i] = a;
    }
    let feet = rows.map(up);
    Ok(Cell {
        spine: up(s.eta),
        feet,
        error: max_bound(feet[0], feet[1]),
    })
}

/// The limb "once along the band" (module docs).
fn goes_once(
    spine: &Spine,
    centre: &Channels,
    read: &[Option<(SpineCell, Cell)>],
    etas: &[Interval],
    start: [Interval; 3],
    closes: bool,
) -> bool {
    let speed = centre.each_ref().map(PatchSpans::deriv_u);
    let going = dot_spans(&speed, &spine.tangent);
    let turning = spine.tangent.each_ref().map(PatchSpans::deriv_u);
    let runs = |sign: f64| {
        etas.iter().enumerate().all(|(su, eta)| {
            let slip = up(*eta * sup(&turning, su));
            certified_lo(going.cell_hull(su, 0) * point(sign)) > slip
        })
    };
    let one_way = runs(1.0) || runs(-1.0);
    if !one_way {
        return false;
    }
    // Within one cell the tangent keeps to one side: read along the
    // middle of what the cell holds, a choice any direction serves.
    let straight = |su: usize| {
        let along: [Interval; 3] = core::array::from_fn(|c| {
            point(geom_core::interval::middle_of(
                spine.tangent[c].cell_hull(su, 0),
            ))
        });
        let toward = spine.tangent[0]
            .scale(along[0])
            .add(&spine.tangent[1].scale(along[1]))
            .add(&spine.tangent[2].scale(along[2]));
        let lengths = spine.levels[0].length(su) * spine.levels[1].length(su);
        let size = point(norm_sup(&along)) * point(certified_hi(lengths));
        read[su].as_ref().is_some_and(|(s, _)| {
            let kept = point(lo(&toward, su)) / size - s.turns[0] - s.turns[1];
            certified_lo(kept) > 0.0
        })
    };
    let n = etas.len();
    if !(straight(0) && (!closes || straight(n - 1))) {
        return false;
    }
    let away: Channels = core::array::from_fn(|c| centre[c].sub(&centre[c].constant(start[c])));
    let rest = 1..if closes { n - 1 } else { n };
    let start_eta = etas[0];
    rest.into_iter()
        .all(|su| certified_lo(inf(&away, su) - etas[su] - start_eta) > 0.0)
}

/// The limb "the branch" (module docs), from the point of `c` nearest the
/// witness.
fn on_the_witness_branch(
    band: &Band,
    spine: &Spine,
    c: &NurbsCurve3<f64>,
    cells: &[(f64, f64)],
) -> bool {
    // Which point is a choice: the nearest cell end, then Newton's steps
    // on the distance, kept while they lower it.
    let far = |u: f64| (c.eval(u) - band.witness).norm();
    let mut u =
        cells.iter().map(|c| c.1).fold(
            cells[0].0,
            |best, u| if far(u) < far(best) { u } else { best },
        );
    let search = geom_core::work::Search::open();
    loop {
        search.round();
        let (d, v) = (band.witness - c.eval(u), c.deriv(u));
        let next = (u + d.dot(v) / v.dot(v)).clamp(0.0, 1.0);
        let nearer = far(next) < far(u);
        if !nearer {
            break;
        }
        u = next;
    }
    let at = c.included::<Interval>().eval(point(u)).to_array();
    let to = band.witness.to_array();
    let away = point(norm_sup(&core::array::from_fn(|k| at[k] - point(to[k]))));
    cells
        .iter()
        .enumerate()
        .filter(|(_, c)| c.0 <= u && u <= c.1)
        .all(|(su, _)| spine.cell(band, su, away).is_some())
}
