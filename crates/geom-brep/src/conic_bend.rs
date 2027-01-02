//! **Which side of a plane a curved edge leaves on when its departure
//! tangent lies in the plane**: the second-order reading of a conic
//! bound, certified, and of a spline bound whether it leaves at all. The boolean's vertex-on-face pass
//! (`topo::boolean::sectors::pierce_side`) and the splitting lane's
//! neighbourhood (`topo::splitting::neighborhood`) both read it here.
//!
//! [`ConicDeparture::of`] reads an edge's departure tangent, extent and
//! [`ConicBend`] (the carrier's jet where the edge leaves the vertex
//! and the bounds its curvature keeps along the carrier);
//! [`conic_bend_side`] turns them into a side of a plane through the
//! vertex, and [`conic_bend_over`] of one that stands up to a slack off it.

use crate::enters::{EntersMaterial, ReferenceNormal};
use geom_core::NonzeroSign;
use geom_core::decision::Escalation;
use geom_core::k_stats::one_sided;
use geom_core::{Band, Decide, Margin, Real, Sign, SizedPass, Vec3};

geom_core::decisions! {
    /// Which side of a plane a conic edge bends to, where its tangent
    /// lies in the plane.
    pub enum ConicBendRead {
        /// The edge lies in the plane over its whole extent.
        Flat,
        /// The edge's lift clears what the reading left out.
        Bend,
        /// The side the edge lifts to.
        Side,
    }
}

/// **How a conic edge bends off its departure tangent** at the vertex
/// it leaves: what [`conic_bend_side`] reads one order down where the
/// tangent lies in a plane.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct ConicBend<T: Real> {
    /// The carrier's curvature vector at the vertex: its second
    /// derivative's part normal to the tangent, per arc length squared.
    pub curvature: Vec3<T>,
    /// What the carrier's curvature is bounded by along the edge.
    pub bounds: BendBounds<T>,
}

/// What bounds the edge off its departure tangent: a conic's curvature,
/// everywhere on its carrier, or how far a spline edge runs.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub enum BendBounds<T: Real> {
    /// A circle or an ellipse: a plane curve whose curvature is at
    /// least `least`, positive, and whose points all lie within `reach`
    /// of the vertex and within `rise` of its tangent line there.
    Planar {
        /// The least curvature anywhere on the carrier.
        least: T,
        /// A bound on every point's distance from the vertex.
        reach: T,
        /// A bound on every point's distance from the tangent line at
        /// the vertex, toward the principal normal.
        rise: T,
        /// A lower bound on the edge's arc length.
        arc: T,
        /// The arc length from the vertex over which the carrier rises
        /// at least `2·sin²(least·s/2)/least` off its tangent line at
        /// `s` ([`conic_bend_side`]).
        lifts_to: T,
    },
    /// A spline or a spiric section: how far the WHOLE edge runs from the
    /// vertex along three directions square to one another, off its cover
    /// ([`geom::Curve3::cover_over`]). They show that the edge lies in a
    /// plane; no least curvature is certified, so they show no side of one.
    ///
    /// Three directions and not one height, since the plane is not known
    /// here: one departure is read against every plane at its vertex. A
    /// height is read as the sum of the three, so an edge that stands off
    /// the plane by less than the band's zero may still not read in it.
    Within {
        /// A unit direction square to the tangent, toward the edge's
        /// farthest sample off it: a plane edge's own plane holds it, so
        /// that `off` is rounding there.
        side: Vec3<T>,
        /// The edge's farthest reach along the tangent.
        along: T,
        /// Its farthest reach along `side`.
        rise: T,
        /// Its farthest reach along `t̂ × side`.
        off: T,
    },
    /// Nothing is certified, so its tie with a plane reads no side: the
    /// bend of a spline or a spiric section that no edge is read with
    /// ([`ConicBend::of`]), or whose edge has no cover.
    Unbounded,
}

/// **Where an edge on a curved carrier leaves a vertex**, read once for
/// both vertex-neighbourhood lanes: a conic, a spiric or a spline, each
/// by its tangent, never its chord.
#[derive(Clone, Copy, Debug)]
pub struct ConicDeparture<T: Real> {
    /// The departure's unit tangent.
    pub tangent: geom_core::UnitVec3<T>,
    /// The edge's extent from below ([`crate::edge_extent_inf`]): no
    /// longer than its arc, which [`conic_bend_side`]'s witness needs.
    pub extent: geom_core::Lever<T>,
    /// How the edge bends off [`Self::tangent`].
    pub bend: ConicBend<T>,
}

impl<T: Decide> ConicDeparture<T> {
    /// The departure of `curve`'s walk out of its vertex (`he_plus`
    /// walks `t₀ → t₁`, [`crate::EdgeCurve::walk_tangents`]).
    ///
    /// # Panics
    ///
    /// On a line carrier ([`ConicBend::of`]).
    #[must_use]
    pub fn of(curve: &crate::EdgeCurve<T>, he_plus: bool) -> Self {
        let (t0, t1) = curve.params();
        let (tangent, _) = curve.walk_tangents(he_plus);
        let extent = crate::edge_extent_inf(curve.carrier(), t0, t1);
        let mut bend = ConicBend::of(
            curve.carrier(),
            tangent,
            curve.walk_departure_deriv2(he_plus),
            t1 - t0,
        );
        if matches!(bend.bounds, BendBounds::Unbounded) {
            bend.bounds = within(curve.carrier(), (t0, t1), he_plus, tangent);
        }
        Self {
            tangent: geom_core::UnitVec3::along(tangent),
            extent,
            bend,
        }
    }
}

/// The share of an edge's reach below which a sample's stand off the
/// tangent is no direction ([`within`]): `2⁻⁴⁰`, far over a sample's
/// rounding, and what it leaves out is under every band's zero.
const SIDE_FLOOR: f64 = 1.0 / (1_u64 << 40) as f64;

/// **How far an edge runs from its vertex** where no curvature bound of its
/// carrier is known, a spline's or a spiric section's ([`BendBounds::Within`]):
/// the edge `carrier` over `(t0, t1)`, read from the end that its walk leaves
/// (`he_plus` walks `t₀ → t₁`) along `tangent`. [`BendBounds::Unbounded`] where the carrier
/// has no cover there.
///
/// **Why it bounds the whole edge.** Every point of the edge is in its
/// cover. A spline's is its control net met with its pieces' nets, and a net
/// holds its curve because every weight is positive, which each spline curve is held
/// to where it is built (`SplineError::NonPositiveWeight`). So no point
/// runs farther along a direction than the cover does.
///
/// The samples pick `side` alone. Any unit direction square to the tangent
/// gives bounds that hold; the pick makes them tight.
fn within<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    he_plus: bool,
    tangent: Vec3<T>,
) -> BendBounds<T> {
    // work-bound: unspendable — every sample is read, and how tight the reaches are turns on how many
    const SAMPLES: u32 = 4;
    let Ok(cover) = carrier.cover_over(geom::cover::ParamWindow::new(t0, t1)) else {
        return BendBounds::Unbounded;
    };
    let base = carrier.eval(if he_plus { t0 } else { t1 });
    let t = tangent.normalize();
    // The farthest any point of the edge stands along a direction: a looser
    // cover shows the edge in a plane less often, and never wrongly.
    let reach = |dir: Vec3<T>| {
        let (least, most) = cover.range_along(base, dir);
        least.abs().max(most.abs())
    };
    let along = reach(t);
    // A straight edge has no side of its own: any will do, and the one it
    // starts with outweighs the samples' rounding.
    let mut side = t.orthonormal_basis().0 * (along * T::from_f64(SIDE_FLOOR));
    for k in 1..SAMPLES {
        let run = carrier.eval(T::station(t0, t1, k, SAMPLES)) - base;
        let run = run - t * run.dot(t);
        let nearer = run.norm_squared() - side.norm_squared();
        side = Vec3::new(
            nearer.select_le_zero(side.x, run.x),
            nearer.select_le_zero(side.y, run.y),
            nearer.select_le_zero(side.z, run.z),
        );
    }
    let side = side.normalize();
    BendBounds::Within {
        side,
        along,
        rise: reach(side),
        off: reach(t.cross(side)),
    }
}

/// **A curve's curvature vector** where its first and second derivatives
/// are `deriv` and `deriv2`: the second derivative's part normal to the
/// tangent, per arc length squared, `(d″ − t̂·(d″·t̂))/|d′|²`.
#[must_use]
pub fn curvature_vector<T: Real>(deriv: Vec3<T>, deriv2: Vec3<T>) -> Vec3<T> {
    let t = deriv.normalize();
    (deriv2 - t * deriv2.dot(t)) / deriv.norm_squared()
}

impl<T: Real> ConicBend<T> {}

impl<T: Decide> ConicBend<T> {
    /// The bend of the conic `carrier` where an edge leaves it: `deriv`
    /// and `deriv2` the carrier's first and second derivatives there,
    /// `span` the edge's parameter span (`t₁ − t₀`).
    ///
    /// # Panics
    ///
    /// On a line carrier, which does not bend.
    #[must_use]
    pub fn of(carrier: &geom::Curve3<T>, deriv: Vec3<T>, deriv2: Vec3<T>, span: T) -> Self {
        let curvature = curvature_vector(deriv, deriv2);
        let bounds = match *carrier {
            // The parameter is the angle, so the arc is `radius·span`
            // long, no point lies further than the diameter, and the arc
            // rises exactly `radius·(1 − cos θ) = 2·radius·sin²(θ/2)` off
            // its tangent at angle `θ`, which grows to `θ = π`; most at
            // `θ = min(span, π)` (the sine form, since `1 − cos θ`
            // cancels to nothing at a small `θ`).
            geom::Curve3::Circle(circle) => {
                let radius = circle.radius();
                BendBounds::Planar {
                    least: T::one() / radius,
                    reach: (radius * span).min(radius * T::from_f64(2.0)),
                    rise: radius
                        * T::from_f64(2.0)
                        * (span.min(T::pi()) * T::from_f64(0.5)).sin().powi(2),
                    arc: radius * span,
                    lifts_to: radius * T::pi(),
                }
            }
            // Semi-axes `a ≥ b`: the curvature runs from `b/a²` at the
            // ends of the minor axis to `a/b²` at the ends of the major,
            // and no point lies further than the major diameter. Off its
            // tangent the arc rises `y' = sin φ ≤ φ ≤ most·s`, so at most
            // `most·S²/2` over its length `S ≤ a·span` (the speed is at
            // most `a`), and never past the major diameter. The speed is
            // at least `b`, so the arc is at least `b·span` long. The
            // lift bound holds while the tangent turns at most a quarter
            // turn at the greatest curvature.
            geom::Curve3::Ellipse(e) => {
                let (a, b) = e.semi_axes_by_size();
                let most = geom::carrier_speed::curvature_hi(carrier);
                BendBounds::Planar {
                    least: b / a.powi(2),
                    reach: a * T::from_f64(2.0),
                    rise: (most * (a * span).powi(2) * T::from_f64(0.5)).min(a * T::from_f64(2.0)),
                    arc: b * span,
                    lifts_to: T::pi() * T::from_f64(0.5) / most,
                }
            }
            geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
                BendBounds::Unbounded
            }
            geom::Curve3::Line(_) => {
                unreachable!("`ConicBend::of` reads a curved carrier, not a line")
            }
        };
        Self { curvature, bounds }
    }
}

/// **A curved edge's side of a plane one order down**, where its
/// departure tangent `dir` read `Zero` against the plane: which side
/// the arc BENDS to. `extent` is the edge's extent
/// from below ([`crate::edge_extent_inf`]): no longer than its arc, so
/// a point at that arc length lies on the edge.
///
/// Put the arc in its own plane, in the frame of its unit tangent `t̂`
/// and principal normal `N̂` at the vertex: a point at arc length `s`
/// sits at `x·t̂ + y·N̂`, so its height over the plane is
/// `x·(t̂·n̂) + y·(N̂·n̂)` exactly. The first term is the first-order
/// residue the Zero left (`|x| ≤ s`), the second the bend.
///
/// **The bend's lower bound.** The tangent turns at the curvature
/// `κ(s) ∈ [least, most]` (`most` the greatest), so its angle `φ(s)` lies between `least·s`
/// and `most·s`. While `most·s ≤ π/2`, `sin φ ≥ sin(least·s)`, and
/// integrating, `y(s) ≥ (1 − cos(least·s))/least
/// = 2·sin²(least·s/2)/least`; on a circle that is the exact rise, out
/// to a half turn (`lifts_to`). So at `l = min(max(extent, arc),
/// lifts_to)` the arc stands at least
///
/// `|N̂·n̂|·2·sin²(least·l/2)/least − |t̂·n̂|·l`
///
/// off the plane on the side `N̂·n̂` names, and a margin that clears the
/// band is the verdict: bending against `n̂` is
/// [`EntersMaterial::Enters`], along it [`EntersMaterial::Exits`]. `l`
/// is no longer than the arc (`extent` and `arc` both bound it from
/// below), so the witness point lies on the edge.
///
/// **Tangent.** Every point of the arc lies in its own plane, within
/// `reach` of the vertex and within `rise` of the tangent line there
/// toward `N̂` ([`BendBounds::Planar`]), so its height is at most
/// `|t̂·n̂|·reach + |N̂·n̂|·rise`; where that reads `Zero` the whole edge
/// lies in the plane to the band, and the verdict is
/// [`EntersMaterial::Tangent`]. A spline or a spiric edge reads it by the three
/// reaches of [`BendBounds::Within`]: a point `d` from the vertex is
/// `t̂·(d·t̂) + ŝ·(d·ŝ) + ŵ·(d·ŵ)`, `ŝ` the side and `ŵ = t̂ × ŝ`, so its
/// height is at most `|t̂·n̂|·along + |ŝ·n̂|·rise + |ŵ·n̂|·off`. The reaches
/// are the whole edge's, so one that runs along the plane for a stretch and
/// leaves it, or leaves it and comes back, does not read `Tangent`.
///
/// # Errors
///
/// The escalation of `geom_brep::ConicBendRead::Bend` or `geom_brep::ConicBendRead::Side`: a
/// bend the band does not separate from the residue, and every spline and
/// spiric edge that its reaches do not show to lie in the plane: no
/// curvature of theirs is bounded here.
pub fn conic_bend_side<T: Decide>(
    dir: Vec3<T>,
    extent: T,
    bend: ConicBend<T>,
    reference_normal: ReferenceNormal<T>,
    band: Band,
) -> Result<EntersMaterial, Escalation<ConicBendRead>> {
    let Some(lift) = Lift::of(dir, extent, bend, reference_normal, band) else {
        return Ok(EntersMaterial::Tangent);
    };
    crate::dihedral::decide_positive(ConicBendRead::Bend, Margin::of(lift.height), band)?;
    lift.side(band)
}

/// What [`conic_bend_over`] read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BendOver {
    /// [`conic_bend_side`]'s verdict.
    Side(EntersMaterial),
    /// The edge is shown to bend off the plane past the band, and what is shown
    /// is no more than the slack may take back.
    WithinSlack,
}

/// **[`conic_bend_side`] of a plane that stands up to `slack` off the edge's
/// vertex.**
///
/// The height that the edge is shown to reach off the plane through its vertex is
/// a length, and the plane read is within the slack of that one. So the slack
/// comes off the height, once, and what is left has to pass the band
/// (`ConicBendRead::Bend`). A slack of nothing leaves the reading, and its
/// record, as [`conic_bend_side`]'s.
///
/// **What is left can fall short where the height alone does not**: no side is
/// read past the slack ([`BendOver::WithinSlack`]). That is an answer where no
/// member of a box is shown the side, and one in the band's gap is not. Where some
/// member may be, the reading stays open beside it, so the box is split.
///
/// It is an answer though the height is a bound from below, which on an ellipse
/// can be far under the edge's true rise. It says that no side was shown, and not
/// that the edge lies in the plane. An escalation asks for a narrower box or
/// another tolerance, and neither brings the bound nearer. A closer bound would
/// show some of these a side. *Not yet*:
/// `work/leafrecord/the-slack-comes-off-in-two-homes-that-record-it-differently.md`.
///
/// # Errors
///
/// [`conic_bend_side`]'s, where the height alone falls short.
pub fn conic_bend_over<T: Decide>(
    dir: Vec3<T>,
    extent: T,
    bend: ConicBend<T>,
    reference_normal: ReferenceNormal<T>,
    slack: T,
    band: Band,
) -> Result<BendOver, Escalation<ConicBendRead>> {
    let Some(lift) = Lift::of(dir, extent, bend, reference_normal, band) else {
        return Ok(BendOver::Side(EntersMaterial::Tangent));
    };
    let read = |height: T, why| one_sided(ConicBendRead::Bend, Margin::of(height), band, why);
    let past = read(
        lift.height - slack,
        "a height that the slack leaves short is asked for alone",
    );
    if past.prunes(SizedPass::Positive).is_some() {
        // The side stands on this reading, so the record holds it.
        let _ = past.rests();
        return lift.side(band).map(BendOver::Side);
    }
    let alone = read(
        lift.height,
        "a height short of the band alone is refused as over no slack",
    );
    if alone.prunes(SizedPass::Positive).is_some() {
        // Some member may be shown its side past the slack: left open there.
        let _ = past.answers(SizedPass::Positive);
        return Ok(BendOver::WithinSlack);
    }
    crate::dihedral::decide_positive(ConicBendRead::Bend, Margin::of(lift.height), band)?;
    lift.side(band).map(BendOver::Side)
}

/// **How far a curved edge is shown to rise off a plane through its vertex.**
struct Lift<T: Real> {
    /// The bend's lift along the plane's normal, signed.
    signed: T,
    /// The lift less the first-order residue: a lower bound on the height that
    /// the edge reaches to the lift's side.
    height: T,
}

impl<T: Decide> Lift<T> {
    /// The lift, `None` where the whole edge lies in the plane
    /// (`ConicBendRead::Flat`).
    fn of(
        dir: Vec3<T>,
        extent: T,
        bend: ConicBend<T>,
        reference_normal: ReferenceNormal<T>,
        band: Band,
    ) -> Option<Self> {
        let n = reference_normal.vec();
        // The first-order residue at arc length `x`: the departure's unit
        // component along `n̂`, times `x`.
        let slope = dir.normalize().dot(n);
        let residue = |x: T| slope * x;
        let normal_part = bend.curvature.dot(n) / bend.curvature.norm();
        let flat = |height: T| {
            let read = crate::dihedral::decide(ConicBendRead::Flat, Margin::of(height), band);
            matches!(read, Ok(Sign::Zero))
        };
        // The bend's lower bound, signed as `N̂·n̂` is. A spiric section and a
        // spline have no bend this reading certifies: they lift nothing, and
        // the margin below cannot clear.
        let (lift, l) = match bend.bounds {
            BendBounds::Planar {
                least,
                reach,
                rise,
                arc,
                lifts_to,
            } => {
                if flat(residue(reach).abs() + normal_part.abs() * rise) {
                    return None;
                }
                let l = extent.max(arc).min(lifts_to);
                let half_turn = (least * l * T::from_f64(0.5)).sin();
                (
                    normal_part * half_turn.powi(2) * T::from_f64(2.0) / least,
                    l,
                )
            }
            BendBounds::Within {
                side,
                along,
                rise,
                off,
            } => {
                let third = dir.normalize().cross(side);
                let stands = |dir: Vec3<T>, reach: T| (dir.dot(n) * reach).abs();
                if flat(residue(along).abs() + stands(side, rise) + stands(third, off)) {
                    return None;
                }
                (T::zero(), extent)
            }
            BendBounds::Unbounded => (T::zero(), extent),
        };
        Some(Self {
            signed: lift,
            height: lift.abs() - residue(l).abs(),
        })
    }

    /// The side the edge lifts to, its height decided past the band. The signed
    /// lift is the one that just cleared, so its sign is decided wherever the
    /// margin was; the arm refuses rather than trusting that.
    fn side(self, band: Band) -> Result<EntersMaterial, Escalation<ConicBendRead>> {
        let side =
            crate::dihedral::decide_nonzero(ConicBendRead::Side, Margin::of(self.signed), band)?;
        Ok(match side {
            NonzeroSign::Negative => EntersMaterial::Enters,
            NonzeroSign::Positive => EntersMaterial::Exits,
        })
    }
}

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use geom::{Curve3, NurbsCurve3};
    use geom_core::spline::KnotVector;
    use geom_core::{Interval, Point3, Tol};

    /// The Bézier pieces of `net`, `degree` control points on from each to
    /// the next, over one unit of parameter each.
    fn spline(degree: usize, net: &[[f64; 3]], weights: &[f64]) -> Curve3<f64> {
        let pieces = (net.len() - 1) / degree;
        let mut knots = vec![0.0; degree + 1];
        for k in 1..=pieces {
            #[allow(clippy::cast_precision_loss)]
            let knot = k as f64;
            knots.extend(vec![knot; if k == pieces { degree + 1 } else { degree }]);
        }
        Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(knots, degree).unwrap(),
                net.iter().copied().map(Point3::from_array).collect(),
                weights.to_vec(),
            )
            .unwrap(),
        ))
    }

    fn band() -> Band {
        let tol = Tol::witness();
        Band::new(tol.eps(), 10.0 * tol.eps()).unwrap()
    }

    /// The side of the plane of normal `n` that the edge `carrier` over
    /// `(t0, t1)` leaves on, from each of its ends; `None` where refused.
    fn sides<T: Decide>(
        carrier: &Curve3<T>,
        (t0, t1): (f64, f64),
        n: [f64; 3],
    ) -> [Option<EntersMaterial>; 2] {
        let (t0, t1) = (T::from_f64(t0), T::from_f64(t1));
        let n = Vec3::from_array(n.map(T::from_f64)).normalize();
        [(t0, true), (t1, false)].map(|(from, he_plus)| {
            let along = carrier.deriv(from);
            let tangent = if he_plus { along } else { -along };
            let bend = ConicBend {
                curvature: curvature_vector(tangent, carrier.deriv2(from)),
                bounds: within(carrier, (t0, t1), he_plus, tangent),
            };
            let extent = crate::edge_extent_inf(carrier, t0, t1).length();
            let reference = ReferenceNormal::of_split_plane(n);
            conic_bend_side(tangent, extent, bend, reference, band()).ok()
        })
    }

    const IN_IT: [Option<EntersMaterial>; 2] = [Some(EntersMaterial::Tangent); 2];

    fn on_both(
        degree: usize,
        net: &[[f64; 3]],
        weights: &[f64],
        over: (f64, f64),
        n: [f64; 3],
    ) -> [Option<EntersMaterial>; 2] {
        let edge = spline(degree, net, weights);
        let plain = sides(&edge, over, n);
        let boxed = sides(
            &edge.fixture_at(geom_core::lift::Stated(Interval::from_f64)),
            over,
            n,
        );
        assert_eq!(plain, boxed, "the scalars disagree on {net:?}");
        plain
    }

    /// An edge in the plane is tangent to it from either end, whichever way
    /// the plane faces: a belly, a weighted belly, a straight run, and an S,
    /// whose ends and middle stand on one line. The same edges turned into
    /// the plane `y = 2x`, whose coordinates round.
    #[test]
    fn a_spline_edge_in_the_plane_is_tangent_to_it() {
        let nets: [(&[[f64; 3]], &[f64]); 4] = [
            (
                &[[1.0, 0.0, 0.0], [1.8, 0.0, 1.0], [1.0, 0.0, 2.0]],
                &[1.0; 3],
            ),
            (
                &[[1.0, 0.0, 0.0], [1.8, 0.0, 1.0], [1.0, 0.0, 2.0]],
                &[1.0, 0.3, 2.0],
            ),
            (
                &[[1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 0.0, 2.0]],
                &[1.0; 3],
            ),
            (
                &[
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 1.0],
                    [-1.0, 0.0, 2.0],
                    [0.0, 0.0, 3.0],
                ],
                &[1.0; 4],
            ),
        ];
        for (net, weights) in nets {
            let degree = net.len() - 1;
            for n in [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]] {
                assert_eq!(
                    on_both(degree, net, weights, (0.0, 1.0), n),
                    IN_IT,
                    "{net:?}"
                );
            }
            let turned: Vec<_> = net.iter().map(|&[x, _, z]| [0.1 * x, 0.2 * x, z]).collect();
            let n = [-2.0, 1.0, 0.0];
            assert_eq!(
                on_both(degree, &turned, weights, (0.0, 1.0), n),
                IN_IT,
                "{turned:?}"
            );
        }
    }

    /// **The whole edge is asked, not its start.** An edge that runs along
    /// the plane for a stretch and leaves it, or leaves it and comes back at
    /// its far end, or stands off it by its weight alone, reads no side of
    /// it from the end it leaves along; the stretch by itself is in it.
    #[test]
    fn a_spline_edge_that_leaves_the_plane_is_not_tangent_to_it() {
        let y = [0.0, 1.0, 0.0];
        let leaves = [
            [0.0, 0.0, 0.0],
            [0.5, 0.0, 1.0],
            [0.0, 0.0, 2.0],
            [-0.5, 0.0, 3.0],
            [0.0, 1.0, 4.0],
        ];
        assert_eq!(on_both(2, &leaves, &[1.0; 5], (0.0, 1.0), y), IN_IT);
        assert_eq!(on_both(2, &leaves, &[1.0; 5], (0.0, 2.0), y)[0], None);
        assert_eq!(on_both(2, &leaves, &[1.0; 5], (0.0, 1.5), y)[0], None);

        // Straight for its first half, so that no in-plane reach stands in
        // for the lift that its second half has.
        let straight = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 2.0],
            [0.0, 0.0, 3.0],
            [0.0, 1.0, 4.0],
        ];
        assert_eq!(on_both(2, &straight, &[1.0; 5], (0.0, 1.0), y), IN_IT);
        assert_eq!(on_both(2, &straight, &[1.0; 5], (0.0, 2.0), y)[0], None);

        let back = [
            [0.0, 0.0, 0.0],
            [0.5, 0.0, 1.0],
            [0.0, 1.0, 2.0],
            [0.5, 0.0, 3.0],
            [0.0, 0.0, 4.0],
        ];
        assert_eq!(on_both(4, &back, &[1.0; 5], (0.0, 1.0), y), [None; 2]);
        assert_eq!(
            on_both(4, &back, &[1.0, 1.0, 1e-3, 1.0, 1.0], (0.0, 1.0), y),
            [None; 2]
        );
    }

    /// Each of the three reaches is counted: a plane that the edge leaves
    /// along its tangent, along its side, or square to both.
    #[test]
    fn a_plane_square_to_any_one_reach_does_not_hold_the_edge() {
        // Leaves along z, bellies toward x, and sways along y to either
        // side of its belly's top, where it stands farthest off.
        let net = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.2, 2.0],
            [1.0, -0.2, 3.0],
            [0.0, 0.0, 4.0],
            [0.0, 0.0, 5.0],
        ];
        for n in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
            let read = on_both(5, &net, &[1.0; 6], (0.0, 1.0), n)[0];
            assert_ne!(read, Some(EntersMaterial::Tangent), "{n:?}");
        }
    }

    /// The band decides it: a belly that also stands a tenth of the zero off
    /// the plane is in it, and one that stands thirty times off is not.
    #[test]
    fn a_spline_edge_within_the_band_of_the_plane_is_tangent_to_it() {
        let eps = Tol::witness().eps();
        for side in [1.0, -1.0] {
            for (off, want) in [(0.1, Some(EntersMaterial::Tangent)), (30.0, None)] {
                let net = [
                    [1.0, 0.0, 0.0],
                    [1.8, side * off * eps, 1.0],
                    [1.0, 0.0, 2.0],
                ];
                let read = on_both(2, &net, &[1.0; 3], (0.0, 1.0), [0.0, 1.0, 0.0]);
                assert_eq!(read, [want; 2], "{side} · {off} of the zero");
            }
        }
    }

    /// A spiric arc is tangent to the plane it is cut by, and to no plane at
    /// an angle to that one.
    #[test]
    fn a_spiric_arc_is_tangent_to_its_own_plane() {
        let arc = Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(3.0, 1.0, Tol::witness()),
            offset: 0.5,
        };
        assert_eq!(sides(&arc, (0.2, 1.5), [1.0, 0.0, 0.0]), IN_IT);
        assert_eq!(sides(&arc, (0.2, 1.5), [1.0, 0.0, 0.1]), [None; 2]);
    }

    /// The reaches are read from the vertex the edge leaves, not from its far
    /// end: this one starts in the plane and stays within nine tenths of
    /// the zero of it, on either side, so it runs past the zero from its own
    /// far end.
    #[test]
    fn a_spline_edges_reaches_are_its_own_vertexs() {
        let h = 0.9 * Tol::witness().eps();
        let net = [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, h, 2.0],
            [0.0, -h, 3.0],
        ];
        let read = on_both(3, &net, &[1.0; 4], (0.0, 1.0), [0.0, 1.0, 0.0]);
        assert_eq!(read[0], Some(EntersMaterial::Tangent));
    }

    /// What an arc of radius a half that leaves a plane tangent to it reads, and
    /// what it leaves on the record: its verdicts, and what it left open. The arc
    /// rises `rise` off the plane at its far end, along the normal or against it,
    /// and the plane stands up to `slack` off.
    fn over<T: Decide>(
        (rise, along): (f64, bool),
        slack: Option<T>,
    ) -> (Result<BendOver, ()>, Vec<String>, Vec<bool>) {
        let k = T::from_f64;
        let radius = 0.5;
        let turn = 2.0 * (rise / (2.0 * radius)).sqrt().asin();
        let frame = geom::Frame::new(
            Point3::new(k(0.0), k(radius), k(0.0)),
            Vec3::unit_z(),
            -Vec3::unit_y(),
        );
        let arc = Curve3::Circle(geom::Circle::new(
            frame,
            geom_core::Size::fixture(k(radius)),
        ));
        let (tangent, bends) = (arc.deriv(k(0.0)), arc.deriv2(k(0.0)));
        let bend = ConicBend::of(&arc, tangent, bends, k(turn));
        let extent = crate::edge_extent_inf(&arc, k(0.0), k(turn)).length();
        let n = Vec3::unit_y() * k(if along { 1.0 } else { -1.0 });
        let n = ReferenceNormal::of_split_plane(n.normalize());
        let bracket = geom_core::k_stats::Bracket::open();
        let read = match slack {
            Some(slack) => conic_bend_over(tangent, extent, bend, n, slack, band()),
            None => conic_bend_side(tangent, extent, bend, n, band()).map(BendOver::Side),
        };
        let log = bracket.finish();
        let said = |v: &geom_core::k_stats::Verdict| format!("{} {:?}", v.predicate, v.sign);
        (
            read.map_err(|_| ()),
            log.verdicts.iter().map(said).collect(),
            (log.escalations.iter())
                .map(|e| e.source.terminal_sliver)
                .collect(),
        )
    }

    /// **The slack comes off the height that the arc is shown to reach**: a side
    /// where what is left passes the band, hidden where it does not, and one
    /// record over a box of the slack as at its members, a slack of nothing among
    /// them. The arc rises to either side.
    #[test]
    fn a_bend_is_read_past_what_the_slack_may_take_back() {
        let eps = Tol::witness().eps();
        let past = 10.0 * eps;
        for along in [true, false] {
            let side = BendOver::Side(if along {
                EntersMaterial::Exits
            } else {
                EntersMaterial::Enters
            });
            let slacks = [
                0.0,
                1e-17,
                1e-15,
                0.5 * eps,
                0.9 * eps,
                1.1 * eps,
                3.0 * eps,
            ];
            let wide = [0.5, 0.9, 1.1, 3.0].map(|x| x * past);
            for slack in slacks.into_iter().chain(wide) {
                for rise in [1.02 * past, 1.2 * past, 2.0 * past, 1e-3, 0.1] {
                    let shown = rise - slack > past;
                    let want = if shown { side } else { BendOver::WithinSlack };
                    let at = format!("rise {rise:e}, slack {slack:e}, along {along}");
                    let member = |s: f64| over::<f64>((rise, along), Some(s));
                    let plain = member(slack);
                    assert_eq!(plain.0, Ok(want), "{at}");
                    assert!(plain.2.is_empty(), "{at}: {:?}", plain.2);
                    if shown {
                        let none = over::<f64>((rise, along), None);
                        assert_eq!(plain, none, "{at}: as with no slack");
                    }
                    // A box of slacks from nothing, which its nominal is, and one
                    // about the slack: where it holds both answers it is open.
                    for (lo, hi) in [(0.0, slack), (0.99 * slack, 1.01 * slack)] {
                        let boxed = over((rise, along), Some(Interval::from_bounds(lo, hi)));
                        let ends = [lo, 0.5 * (lo + hi), hi].map(member);
                        if ends[0] == ends[2] {
                            assert_eq!(boxed, ends[1], "{at}: {lo:e} to {hi:e}");
                        } else {
                            assert_eq!(boxed.2, [false], "{at}: {lo:e} to {hi:e}");
                        }
                    }
                }
            }
        }
    }

    /// **A height short of the band alone is refused as it is over no slack**, and
    /// an arc within the zero of the plane lies in it, whatever the slack.
    #[test]
    fn a_bend_short_of_the_band_reads_the_same_over_a_slack() {
        let eps = Tol::witness().eps();
        for rise in [0.5 * eps, 3.0 * eps, 9.0 * eps] {
            let none = over::<f64>((rise, true), None);
            let lies = Ok(BendOver::Side(EntersMaterial::Tangent));
            assert_eq!(none.0, if rise < eps { lies } else { Err(()) });
            for slack in [0.0, 1e-17, 2.0 * eps, 30.0 * eps] {
                assert_eq!(over::<f64>((rise, true), Some(slack)), none, "{rise:e}");
            }
        }
    }

    /// **The slack comes off what the first order's residue left of the lift.**
    /// An arc rises 12 zeros off its tangent, which slopes half a zero back
    /// against the plane over the arc: 11.5 stand off it, of which a slack of
    /// 1.8 leaves less than the band's 10. Red where the slack comes off the lift.
    #[test]
    fn a_slack_and_a_slope_both_come_off_the_lift() {
        let eps = Tol::witness().eps();
        let (radius, rise) = (0.5, 12.0 * eps);
        let turn = 2.0 * (rise / (2.0 * radius)).sqrt().asin();
        let frame = geom::Frame::new(
            Point3::new(0.0, radius, 0.0),
            Vec3::unit_z(),
            -Vec3::unit_y(),
        );
        let arc = Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(radius)));
        let (tangent, bends) = (arc.deriv(0.0), arc.deriv2(0.0));
        let bend = ConicBend::of(&arc, tangent, bends, turn);
        let extent = crate::edge_extent_inf(&arc, 0.0, turn).length();
        let slope = 0.5 * eps / (radius * turn);
        let n = Vec3::unit_y() - tangent.normalize() * slope;
        let n = ReferenceNormal::of_split_plane(n.normalize());
        let read = |slack: f64| conic_bend_over(tangent, extent, bend, n, slack, band()).ok();
        assert_eq!(read(1.4 * eps), Some(BendOver::Side(EntersMaterial::Exits)));
        assert_eq!(read(1.8 * eps), Some(BendOver::WithinSlack));
    }
}
