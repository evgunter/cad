//! **Which side of a plane a curved edge leaves on when its departure
//! tangent lies in the plane**: the second-order reading of a conic
//! bound, certified, and of a spline bound whether it leaves at all. The boolean's vertex-on-face pass
//! (`topo::boolean::sectors::pierce_side`) and the splitting lane's
//! neighbourhood (`topo::splitting::neighborhood`) both read it here.
//!
//! [`ConicDeparture::of`] reads an edge's departure tangent, extent and
//! [`ConicBend`] (the carrier's jet where the edge leaves the vertex
//! and the bounds its curvature keeps along the carrier);
//! [`conic_bend_side`] turns them into a side of a plane.

use crate::enters::{EntersMaterial, ReferenceNormal};
use geom_core::NonzeroSign;
use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Margin, Real, Sign, Vec3};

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
    /// A circle or an ellipse, whose every point is known off its jet at
    /// the vertex ([`ConicBend::of`]).
    Planar {
        /// A bound on every point's offset along the tangent at the
        /// vertex.
        reach: T,
        /// The farthest any point of the edge stands off the tangent line
        /// at the vertex, toward the principal normal.
        rise: T,
        /// A bound on the offset along the tangent of the point that
        /// stands `rise` off it.
        along: T,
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
            // The parameter is the (eccentric) angle, so the point `φ` on
            // from the vertex is `d′·sin φ + d″·(1 − cos φ)` off it
            // exactly. Its rise off the tangent line is `|d″ − t̂·(d″·t̂)|`
            // times `1 − cos φ`, which grows to `φ = π`, and is written
            // `2·sin²(φ/2)`, since `1 − cos φ` cancels to nothing at a
            // small `φ`. Along the line the two terms are added as though
            // both were greatest at one `φ`, which over a long arc comes
            // to more than the curve's longest diameter, and no two of its
            // points stand farther apart than that.
            geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_) => {
                let longest = match carrier {
                    geom::Curve3::Ellipse(e) => e.semi_axes_by_size().0 * T::from_f64(2.0),
                    // A circle's speed is its radius.
                    _ => deriv.norm() * T::from_f64(2.0),
                };
                let speed = deriv.norm();
                let turned = span.min(T::pi());
                let versed = (turned * T::from_f64(0.5)).sin().powi(2) * T::from_f64(2.0);
                let slid = (deriv2.dot(deriv) / speed).abs() * versed;
                let quarter = T::pi() * T::from_f64(0.5);
                BendBounds::Planar {
                    reach: (speed * turned.min(quarter).sin() + slid).min(longest),
                    rise: curvature.norm() * speed.powi(2) * versed,
                    along: (speed * turned.sin().abs() + slid).min(longest),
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
/// from below ([`crate::edge_extent_inf`]), which a spline's or a spiric
/// section's refusal quotes its residue at.
///
/// Put the arc in its own plane, in the frame of its unit tangent `t̂`
/// and principal normal `N̂` at the vertex: its point `x·t̂ + y·N̂` stands
/// `x·(t̂·n̂) + y·(N̂·n̂)` over the plane exactly. The first term is the
/// first-order residue the Zero left, the second the bend.
///
/// **The bend.** A circle's and an ellipse's point that stands farthest
/// off its tangent line is known ([`BendBounds::Planar`]): `rise` off it,
/// and no more than `along` along it. So that point of the edge stands at
/// least
///
/// `|N̂·n̂|·rise − |t̂·n̂|·along`
///
/// off the plane on the side `N̂·n̂` names, and a margin that clears the
/// band is the verdict: bending against `n̂` is
/// [`EntersMaterial::Enters`], along it [`EntersMaterial::Exits`]. A bound
/// off the least curvature of the whole carrier would not do: an ellipse
/// at the end of its major axis bends by the cube of its ratio more than
/// where it is flattest.
///
/// **Tangent.** Every point of the arc lies in its own plane, within
/// `reach` of the vertex along the tangent and within `rise` of the tangent
/// line there toward `N̂` ([`BendBounds::Planar`]), so its height is at most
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
    let n = reference_normal.vec();
    // The first-order residue `x` along the tangent: the departure's unit
    // component along `n̂`, times `x`.
    let slope = dir.normalize().dot(n);
    let residue = |x: T| slope * x;
    let normal_part = bend.curvature.dot(n) / bend.curvature.norm();
    let flat = |height: T| {
        let read = crate::dihedral::decide(ConicBendRead::Flat, Margin::of(height), band);
        matches!(read, Ok(Sign::Zero))
    };
    // The rise off the plane, signed as `N̂·n̂` is. A spiric section and a
    // spline have no bend this reading certifies: they lift nothing, and
    // the margin below cannot clear.
    let (lift, l) = match bend.bounds {
        BendBounds::Planar { reach, rise, along } => {
            if flat(residue(reach).abs() + normal_part.abs() * rise) {
                return Ok(EntersMaterial::Tangent);
            }
            (normal_part * rise, along)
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
                return Ok(EntersMaterial::Tangent);
            }
            (T::zero(), extent)
        }
        BendBounds::Unbounded => (T::zero(), extent),
    };
    crate::dihedral::decide_positive(
        ConicBendRead::Bend,
        Margin::of(lift.abs() - residue(l).abs()),
        band,
    )?;
    // The signed lift is the one that just cleared, so its sign is
    // decided wherever the margin was; the arm refuses rather than
    // trusting that.
    Ok(
        match crate::dihedral::decide_nonzero(ConicBendRead::Side, Margin::of(lift), band)? {
            NonzeroSign::Negative => EntersMaterial::Enters,
            NonzeroSign::Positive => EntersMaterial::Exits,
        },
    )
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

    /// **A conic's rise and its offsets along its tangent bound every point
    /// of the edge, and the rise is met**: from the ends of either axis and
    /// between them, on a circle and on a long ellipse, over a short arc, a
    /// quarter, past a half and a whole turn.
    ///
    /// Mutants: the rise at the least curvature of the carrier; the slide of
    /// `d″` along the tangent left out; the offsets not held to the longest
    /// diameter.
    #[test]
    fn a_conics_rise_is_its_farthest_points() {
        use core::f64::consts::{FRAC_PI_2, TAU};
        for (a, b) in [(1.0, 1.0), (1.0, 0.7), (1.0, 0.01), (0.01, 1.0)] {
            let point = |t: f64| Vec3::new(a * t.cos(), b * t.sin(), 0.0);
            let carrier = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            ));
            for t0 in [0.0, 0.3, FRAC_PI_2, 2.5] {
                for span in [0.02, 0.9, FRAC_PI_2, 2.8, 4.0, TAU] {
                    let at = format!("({a}, {b}) from {t0} over {span}");
                    let (d1, d2) = (carrier.deriv(t0), carrier.deriv2(t0));
                    let bend = ConicBend::of(&carrier, d1, d2, span);
                    let BendBounds::Planar { reach, rise, along } = bend.bounds else {
                        panic!("{at}: planar")
                    };
                    assert!(
                        reach.max(along) <= 2.0 * a.max(b),
                        "{at}: past its diameter"
                    );
                    let (t, n) = (d1.normalize(), bend.curvature.normalize());
                    let (mut top, mut there) = (0.0_f64, 0.0);
                    for k in 0..=2000 {
                        let run = point(t0 + span * f64::from(k) / 2000.0) - point(t0);
                        assert!(run.dot(t).abs() <= reach + 1e-12, "{at}: reach");
                        if run.dot(n) > top {
                            (top, there) = (run.dot(n), run.dot(t).abs());
                        }
                    }
                    assert!((top - rise).abs() <= 1e-5 * rise, "{at}: {top} of {rise}");
                    assert!(there <= along + 2e-3, "{at}: {there} along of {along}");
                }
            }
        }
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
}
