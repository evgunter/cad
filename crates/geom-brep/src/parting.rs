//! **How far two faces part off a shared edge**: the one meter an edge's
//! class is read by, a crease or a tangency (`crates/topo/README.md`,
//! the material wedge-angle predicate).
//!
//! At a station the faces leave the edge at the angle `θ` between their
//! tangent planes, taken off the nearest of `0`, `π` and `2π`, and bend
//! toward or from each other by their relative normal curvature across
//! the edge, `κ_rel`. The greatest parting the first two orders give
//! over the narrower face's run `R` off the station is
//!
//! `m = max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²)`,
//!
//! which is `sin θ·R − ½|κ_rel|R²` where the run ends first
//! (`q = |κ_rel|·R / sin θ ≤ 1`) and `sin²θ / 2|κ_rel|` where the bend
//! turns the faces back first: `sin θ · R·g(q)`,
//! `g(q) = (1 − ½·min(q, 1)) / max(q, 1)`. The curvature is read
//! unsigned, so whichever way the bend goes it takes parting off.
//!
//! **`s` is the distance off the station along the plane across the
//! edge.** A run read as a straight distance from the station to a point
//! of the face ([`crate::ReadAcross`]) is no longer than the face's
//! section to that point, so it is a run from below.
//!
//! A crease is read from below, the run from below and the curvature
//! from above, and a tangency from above, the other way round; a parting
//! that is neither is in band. `m` grows with `sin θ` and `R` and
//! shrinks with `|κ_rel|`, so the two readings hold the parting between
//! them.
//!
//! # The relative curvature's two bounds
//!
//! The plane across the edge holds both faces' normals, so each face's
//! section by it is a normal section, of the curvature `kᵢ` the face has
//! along its own direction square to the edge, `n̂ᵢ × τ̂`, read against its
//! own normal. Take `k₂` with the sign of `n̂₁·n̂₂`, so the two are read
//! against normals on one side. In the frame of the first face's tangent
//! plane the first section is `½k₁s²` and the second the line at `θ` with
//! its own bend, whose second-order coefficient, along the second face's
//! direction, is `k₂·cos θ − k₁·cos²θ` twice over: that is
//! `cos θ·[(k₂ − k₁) + k₁(1 − cos θ)]`. As `θ ∈ [0, π/2]`,
//! `1 − cos θ ≤ sin²θ`, and the frame may be either face's, so
//!
//! `|κ_rel| ≤ min(|k₁ − k₂| + sin²θ·K, |k₁| + |k₂|)` and
//! `|κ_rel| ≥ (1 − sin²θ)·(|k₁ − k₂| − sin²θ·K)`, `K = max(|k₁|, |k₂|)`,
//!
//! the lower one's factor for `cos θ ≥ 1 − sin²θ`. `|k₁ − k₂|` alone is
//! no bound from above: two faces of one large curvature at a shallow
//! angle read zero by it, and are off by `sin²θ·K`.
//!
//! **`θ` past `π/2` does not arise.** Two tangent planes meet at an angle
//! and its supplement; the parting is off the nearest coincidence of the
//! planes, so `θ` is the acute one, and `sin θ` is one value for both.
//! A wedge near `0` or `2π`, whose outward normals are opposed, is read
//! the same way: `n̂₁·n̂₂ < 0` there, and turning the second normal over
//! turns `k₂`'s sign with it, so the difference is still the two
//! sections' own.

use crate::extent::bent_run_lever;
use geom_core::k_stats::{decide_reported, detached, splice, splice_superseded};
use geom_core::{Band, Decide, Decided, Indeterminate, Lever, Margin, Point3, Real, Sign, Vec3};

use crate::dihedral::{DIHEDRAL_WEDGE_ROWS, FaceJet, Station};
use crate::reach::ReachBounds;

/// **What is known of the edge at the point a class is read at**.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Aim<T: Real> {
    /// The point alone.
    Point,
    /// The edge's direction there.
    Along(Vec3<T>),
    /// The station of the edge itself.
    At(Station<T>),
}

impl<T: Real> Aim<T> {
    /// The edge's direction, where it is known.
    pub(crate) fn tangent(&self) -> Option<Vec3<T>> {
        match self {
            Self::Point => None,
            Self::Along(tangent) => Some(*tangent),
            Self::At(station) => Some(station.tangent()),
        }
    }

    /// The station, where the point is one.
    pub(crate) fn station(&self) -> Option<&Station<T>> {
        match self {
            Self::At(station) => Some(station),
            Self::Point | Self::Along(_) => None,
        }
    }
}

/// **Two faces' relative curvature across an edge at a station**, held
/// between two bounds, unsigned (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AcrossBend<T> {
    below: T,
    above: T,
}

impl<T: Decide> AcrossBend<T> {
    /// The bounds at `p` off the faces' own curvatures along the
    /// directions square to `tangent`, their normals at the sine `sin`.
    pub(crate) fn along(
        [f1, f2]: [FaceJet<'_, T>; 2],
        p: Point3<T>,
        tangent: Vec3<T>,
        sin: T,
    ) -> Self {
        let tau = tangent.normalize();
        let own = |f: FaceJet<'_, T>| {
            let (n, length) = f.normal(p).direction_and_length();
            (f.bend(p, n.cross(tau).normalize(), length), n)
        };
        let ((k1, n1), (k2, n2)) = (own(f1), own(f2));
        // copysign-mint: asked — the second face's curvature is read against the normal on the first's side
        Self::of(k1, k2 * n1.dot(n2).unit_sign(), sin)
    }

    /// The bounds of two sections' curvatures `k1` and `k2`, read against
    /// normals on one side.
    fn of(k1: T, k2: T, sin: T) -> Self {
        let turn = sin.powi(2) * k1.abs().max(k2.abs());
        let apart = (k1 - k2).abs();
        Self {
            below: ((T::one() - sin.powi(2)) * (apart - turn)).max(T::zero()),
            above: (apart + turn).min(k1.abs() + k2.abs()),
        }
    }

    /// The bounds where the edge's direction is not in hand: nothing from
    /// below, and from above the two faces' greatest curvatures.
    pub(crate) fn any_way(faces: [FaceJet<'_, T>; 2], p: Point3<T>) -> Self {
        let [a, b] = faces.map(|f| f.sharpest_bend(p));
        Self {
            below: T::zero(),
            above: a + b,
        }
    }
}

/// The lever the sine is metered over at the run `run`: `R·g(q)`
/// (module docs).
fn lever_over<T: Real>(sin: T, bend: T, run: Lever<T>) -> Lever<T> {
    let q = bend * run.length() / sin;
    let kept = (T::one() - q.min(T::one()) / T::integer(2)) / q.max(T::one());
    bent_run_lever(run, kept)
}

/// The parting at `run`, decided. Where the sine and the bend may both be
/// zero the bend's turning point is `0/0` and `run` meters nothing, though
/// both are read: no parting is proven there, the least a parting can be,
/// a Zero. A sine or a run that is not read stays unread.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the first order where the bend's turning point is 0/0: spliced where it reads zero, superseded where the least parting stands for it"
)]
fn at_run<T: Decide>(
    sin: T,
    bend: T,
    run: Lever<T>,
    band: Band,
) -> Result<(Decided, Lever<T>), Indeterminate> {
    let name = DIHEDRAL_WEDGE_ROWS.name;
    let lever = lever_over(sin, bend, run);
    let unread = |lever: Lever<T>| sin.is_poison() || !lever.length().is_bounded();
    if !unread(lever) || unread(run) {
        return Ok((
            decide_reported(name, Margin::levered(sin, lever), band)?,
            lever,
        ));
    }
    let (first, log) = detached(|| decide_reported(name, Margin::levered(sin, run), band));
    if matches!(&first, Ok(d) if d.sign == Sign::Zero) {
        splice(log);
        return first.map(|decided| (decided, run));
    }
    splice_superseded(log);
    if bend.is_poison() {
        return Ok((
            decide_reported(name, Margin::levered(sin, lever), band)?,
            lever,
        ));
    }
    let none = bent_run_lever(run, T::zero());
    Ok((
        decide_reported(name, Margin::of(none.length()), band)?,
        none,
    ))
}

/// The parting's lever over the run `above` from above. Where the sine
/// and the bend may both be zero it is the first order's, the run, which
/// the parting is never past.
fn lever_above<T: Real>(sin: T, bend: AcrossBend<T>, above: Lever<T>) -> Lever<T> {
    let lever = lever_over(sin, bend.below, above);
    if lever.length().is_bounded() {
        lever
    } else {
        above
    }
}

/// The levers of the parting from below and from above, undecided: what
/// a refusal weighs where the parting is not asked.
pub(crate) fn levers<T: Decide>(
    sin: T,
    bend: AcrossBend<T>,
    reach: ReachBounds<'_, T>,
    station: Option<&Station<T>>,
) -> [Lever<T>; 2] {
    let run = station
        .and_then(|station| reach.run_at(station))
        .unwrap_or_else(|| reach.run());
    [
        lever_over(sin, bend.above, run),
        lever_above(sin, bend, reach.run_above()),
    ]
}

/// **The parting at a station, decided** (module docs): Positive a
/// crease, Zero a tangency, with the levers the sine was metered over from
/// below and from above, the crease's below in both. The run at the
/// station itself is read only where the run every station has does not
/// settle a crease ([`crate::ReadAcross::run_at`]). At a point that is no
/// station of the edge (a vertex, where a run across one edge is the
/// face's extent off no other) the run is the faces' reach.
///
/// # Errors
///
/// The parting in band from below, or from above where it is Zero from
/// below; the straddle, where the two read apart.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the run every station has, then the station's own where that settles no crease, then the parting from above; the rung that answers is spliced and the ones it stands over superseded"
)]
pub(crate) fn decide_parting<T: Decide>(
    sin: T,
    bend: AcrossBend<T>,
    reach: ReachBounds<'_, T>,
    station: Option<&Station<T>>,
    band: Band,
) -> Result<(Decided, [Lever<T>; 2]), Indeterminate> {
    let reach = if station.is_some() {
        reach
    } else {
        reach.alone()
    };
    let (mut lower, mut log) = detached(|| at_run(sin, bend.above, reach.run(), band));
    let settled = matches!(&lower, Ok((d, _)) if d.sign != Sign::Zero);
    if !settled && let Some(run) = station.and_then(|station| reach.run_at(station)) {
        splice_superseded(log);
        (lower, log) = detached(|| at_run(sin, bend.above, run, band));
    }
    splice(log);
    let (lower, lever) = lower?;
    if lower.sign != Sign::Zero {
        return Ok((lower, [lever, lever]));
    }
    let name = DIHEDRAL_WEDGE_ROWS.name;
    let above = reach.run_above();
    let tangency = |lower| Ok((lower, [lever, lever_above(sin, bend, above)]));
    // The first order, which the parting is never past.
    let (first, log) = detached(|| decide_reported(name, Margin::levered(sin, above), band));
    if matches!(&first, Ok(d) if d.sign == Sign::Zero) {
        splice(log);
        return tangency(lower);
    }
    // Where the sine may be zero, where the bend turns the faces back is
    // not read, and what they part by there is: no parting is past it,
    // whatever the run. A bend read as nothing from below bounds nothing,
    // and the first order's reading stands.
    let turned = sin / (T::integer(2) * bend.below * above.length());
    let lever = [
        lever_over(sin, bend.below, above),
        bent_run_lever(above, turned),
    ]
    .into_iter()
    .find(|lever| lever.length().is_bounded());
    let second = match lever {
        Some(lever) => {
            splice_superseded(log);
            decide_reported(name, Margin::levered(sin, lever), band)?
        }
        None => {
            splice(log);
            first?
        }
    };
    if second.sign == Sign::Zero {
        return tangency(lower);
    }
    Err(geom_core::k_stats::straddle(
        DIHEDRAL_WEDGE_ROWS.straddle,
        lower,
        second,
        band,
    ))
}

/// **A station that is no tangency's**, as the refusal it reads: the
/// parting Zero from above and the sine at the faces' arm, from below,
/// off zero, a joint drawn just off tangent. In band the sine's own
/// refusal, past it the straddle of the two readings.
pub(crate) fn sliver_at<T: Decide>(
    faces: [FaceJet<'_, T>; 2],
    station: &Station<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<(), Indeterminate> {
    let p = station.point();
    let [n1, n2] = faces.map(|f| f.normal(p));
    let sin = n1.cross(n2).norm() / (n1.norm() * n2.norm());
    let bend = AcrossBend::along(faces, p, station.tangent(), sin);
    let Ok((parting, _)) = decide_parting(sin, bend, reach, Some(station), band) else {
        return Ok(());
    };
    if parting.sign != Sign::Zero {
        return Ok(());
    }
    let arm = faces
        .into_iter()
        .fold(reach, |reach, f| reach.folded(f.arm(p)))
        .below();
    let angle = decide_reported(DIHEDRAL_WEDGE_ROWS.name, Margin::levered(sin, arm), band)?;
    if angle.sign == Sign::Positive {
        return Err(geom_core::k_stats::straddle(
            DIHEDRAL_WEDGE_ROWS.straddle,
            parting,
            angle,
            band,
        ));
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::*;
    use geom::Surface;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Interval, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// `m` at a run and a bend, both exact.
    fn parting(sin: f64, bend: f64, run: f64) -> f64 {
        sin * lever_over(sin, bend, fixture_lever(run)).length()
    }

    /// The lever's closed form is the greatest of `sin·s − ½·bend·s²`
    /// over the run, sampled as far as the bend leaves any.
    #[test]
    fn the_lever_is_the_greatest_parting_over_the_run() {
        for (sin, bend, run) in [
            (1e-4, 1e3, 1.0),
            (1e-4, 1e3, 1e-7),
            (0.3, 0.0, 2.0),
            (1.0, 1e3, 1.0),
            (2e-3, 2.0, 1e-3),
        ] {
            let far = run.min(2.0 * sin / bend);
            let greatest = (0..=100_000)
                .map(|i| far * f64::from(i) / 1e5)
                .map(|s| sin * s - bend * s * s / 2.0)
                .fold(0.0, f64::max);
            let read = parting(sin, bend, run);
            assert!(
                read >= greatest * (1.0 - 1e-12) && read <= greatest * (1.0 + 1e-3) + 1e-18,
                "sin {sin}, bend {bend}, run {run}: {read:e} against {greatest:e}"
            );
        }
        // No bend reads nothing at no angle, and an unbounded one closes.
        assert_eq!(parting(0.0, 1.0, 1.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            parting(1.0, f64::INFINITY, 1.0).to_bits(),
            0.0_f64.to_bits()
        );
    }

    /// **The lesser of `sin θ·R` and `sin²θ/2κ` is not the parting**: at
    /// `R = sin θ/2κ` it reads 4/3 of it. Here it is past the escalation
    /// band, `1.2·Kε`, where the faces part by `0.9·Kε`.
    #[test]
    fn the_exact_form_is_in_band_where_the_lesser_of_the_two_is_past_it() {
        let bend = 1.0_f64;
        let sin = (2.4 * band().escalate() * bend).sqrt();
        let run = sin / (2.0 * bend);
        let lesser = (sin * run).min(sin * sin / (2.0 * bend));
        assert!(lesser > band().escalate(), "{lesser:e}");
        assert!((lesser / parting(sin, bend, run) - 4.0 / 3.0).abs() < 1e-9);
        let read = decide_parting(
            sin,
            AcrossBend {
                below: bend,
                above: bend,
            },
            ReachBounds::exact(fixture_lever(run)),
            None,
            band(),
        );
        assert!(read.is_err(), "{read:?}");
    }

    /// **The bend's bounds hold the sections' own second order.** Two
    /// sections, a circle of curvature `k₁` along the first face's
    /// tangent and one of `k₂` at `θ` from it, both through the station:
    /// the second difference of their gap off the first tangent, at a
    /// step of the second section, against the bounds. Among them two of
    /// one curvature, whose `|k₁ − k₂|` is zero and whose gap is not.
    #[test]
    fn the_bends_bounds_hold_the_sections_second_order() {
        // The point of a section of curvature `k` at arc length `s`.
        let on = |k: f64, s: f64| {
            if k == 0.0 {
                (s, 0.0)
            } else {
                ((k * s).sin() / k, (1.0 - (k * s).cos()) / k)
            }
        };
        let mut short = 0;
        for theta in [1e-3_f64, 0.05, 0.4, 1.0, 1.5] {
            for (k1, k2) in [
                (1.0, 1.0),
                (1.0, 0.98),
                (1.0, -0.4),
                (0.0, 0.7),
                (-0.6, -0.6),
                (0.3, 1.0),
            ] {
                let (sin, cos) = theta.sin_cos();
                // The second section's height off the first's, both read
                // off the first tangent, at the same place along it.
                let gap = |s: f64| {
                    let (x, y) = on(k2, s);
                    let (x, y) = (x * cos - y * sin, x * sin + y * cos);
                    let first = if k1 == 0.0 {
                        0.0
                    } else {
                        (1.0 - (1.0 - (k1 * x).powi(2)).sqrt()) / k1
                    };
                    y - first
                };
                let h = 1e-3;
                let second = ((gap(h) + gap(-h) - 2.0 * gap(0.0)) / (h * h)).abs();
                let AcrossBend { below, above } = AcrossBend::of(k1, k2, sin);
                assert!(
                    below - 1e-5 <= second && second <= above + 1e-5,
                    "θ {theta}, k {k1} and {k2}: {second} outside {below}..{above}"
                );
                if (k1 - k2).abs() + 1e-4 < second {
                    short += 1;
                }
            }
        }
        assert!(short > 5, "|k₁ − k₂| alone is short at {short}");
    }

    /// **A cusp's curvatures are read on one side**: a cylinder resting on
    /// a plane, and one resting in a cylinder of a larger radius, read the
    /// same bend whichever way the second face's normal points, `1/r` and
    /// `1/r − 1/R`; from outside each other `1/r + 1/R`.
    #[test]
    fn the_bend_is_read_on_one_side_whatever_way_the_normals_point() {
        let at = Point3::new(0.0, 0.0, 0.0);
        let cylinder = |radius: f64, up: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, up * radius),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        };
        let plane = |up: f64| Surface::Plane {
            frame: geom::Frame::new(at, Vec3::new(0.0, 0.0, up), Vec3::unit_x()),
        };
        let bend = |a: &Surface<f64>, b: &Surface<f64>| {
            let read = AcrossBend::along(
                [FaceJet::Implicit(a), FaceJet::Implicit(b)],
                at,
                Vec3::unit_x(),
                0.0,
            );
            assert!((read.below - read.above).abs() < 1e-12, "{read:?}");
            read.above
        };
        let small = cylinder(0.5, 1.0);
        for up in [1.0, -1.0] {
            assert!((bend(&small, &plane(up)) - 2.0).abs() < 1e-12);
        }
        assert!((bend(&small, &cylinder(2.0, 1.0)) - 1.5).abs() < 1e-12);
        assert!((bend(&small, &cylinder(2.0, -1.0)) - 2.5).abs() < 1e-12);
    }

    /// **Two planes at a zero angle over a box read a tangency**, though
    /// the bend's turning point is `0/0` there.
    #[test]
    fn two_planes_at_no_angle_over_a_box_are_tangent() {
        let zero = Interval::from_f64(0.0);
        let sin = Interval::from_bounds(0.0, 1e-16);
        let read = decide_parting(
            sin,
            AcrossBend {
                below: zero,
                above: zero,
            },
            ReachBounds::exact(fixture_lever(Interval::from_f64(1.0))),
            None,
            band(),
        );
        assert!(
            matches!(read, Ok((d, _)) if d.sign == Sign::Zero),
            "{read:?}"
        );
    }

    /// **A wall tangent to a floor at `Interval` reads a tangency**, its
    /// normals parallel to rounding, over a reach read whole or from below
    /// alone.
    #[test]
    fn a_wall_tangent_to_a_floor_over_a_box_is_a_tangency() {
        let v = |x: f64, y: f64, z: f64| {
            geom_core::Vec3::new(
                Interval::from_f64(x),
                Interval::from_f64(y),
                Interval::from_f64(z),
            )
        };
        let origin = Point3::origin();
        let third = Interval::one() / Interval::from_f64(3.0);
        let floor = Surface::Plane {
            frame: geom::Frame::new(origin, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
        };
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                origin + v(0.0, 0.0, 1.0) * third,
                v(0.0, 1.0, 0.0),
                v(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(third, Tol::witness()),
        };
        let line = geom::Curve3::line(origin, geom_core::UnitVec3::exact_y());
        let one = fixture_lever(Interval::one());
        for reach in [ReachBounds::exact(one), ReachBounds::below_only(one)] {
            let read = crate::dihedral::must_carry_over_edge(
                &floor,
                &wall,
                &line,
                Interval::from_f64(0.0),
                Interval::one(),
                reach,
                band(),
            );
            assert_eq!(read, crate::MustCarryVerdict::JetDeterminate);
        }
    }
}
