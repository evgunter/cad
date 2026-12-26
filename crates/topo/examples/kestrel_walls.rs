//! **A rational spline wall's volume holds its closed form at every
//! degree.** The solid is the quarter cylinder's segment: the unit
//! quarter arc and its chord, risen `H`, the arc's wall one rational
//! Bézier net. The net is the degree-2 arc's homogeneous net times
//! positive polynomials, which move no point, so the volume is
//! `(π/4 − 1/2)·H` whatever the bidegree. (Past a
//! price in both degrees and the spans, the lane refuses for its cost,
//! `PropsError::WallCostly`.)
//!
//! The wall's quadrature reads its flux's second partials over the fifth
//! power of the weight, `5p` in each direction: at bidegree (13, 2) that
//! is degree 65 and at (21, 1) 105, whose binomials no `f64` holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, SurfacePair,
};
use geom_core::lift::Embed;
use geom_core::spline::KnotVector;
use geom_core::spline::derivative::row_product;
use geom_core::{CertifiedBounds, Decide, Interval, Point3, Real, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart};
use topo::test_support::Finishing as _;
use topo::{AtRestBody, AtRestPolicy, Body, CertifiedPolicy, SurfaceKey};

/// The solid's height.
const H: f64 = 2.0;

fn tol() -> Tol {
    Tol::witness()
}

/// An uneven factor's coefficients, in turn, so that no elevation alone
/// gives the net.
const UNEVEN: [f64; 3] = [1.0, 1.25, 0.875];

/// The quarter wall at bidegree `(p, q)`, `p ≥ 2`, `q ≥ 1`: `u` along the
/// arc, `v` up it, both over `[0, 1]`, its net the arc's times factors of
/// the coefficients `factor` in turn.
fn wall((p, q): (usize, usize), factor: [f64; 3]) -> NurbsSurface<f64> {
    let mul = |a: &[f64], b: &[f64]| row_product(a, b).unwrap();
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let factor = |n: usize| -> Vec<f64> { (0..=n).map(|i| factor[i % 3]).collect() };
    let (gu, gv) = (factor(p - 2), factor(q - 1));
    let [x, y, wu] = [[1.0, s, 0.0], [0.0, s, 1.0], [1.0, s, 1.0]].map(|r| mul(&r, &gu));
    let (z, wv) = (mul(&[0.0, H], &gv), mul(&[1.0, 1.0], &gv));
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for i in 0..=p {
        for j in 0..=q {
            control.push(Point3::new(x[i] / wu[i], y[i] / wu[i], z[j] / wv[j]));
            weights.push(wu[i] * wv[j]);
        }
    }
    let kv = |p| KnotVector::bezier(p, (0.0, 1.0)).unwrap();
    NurbsSurface::new(kv(p), kv(q), control, weights).unwrap()
}

/// The wall's boundary at `v = 0` or `1` (`row`), or at `u = 0` or `1`,
/// run from 0 to 1 and stated as its image on the wall.
fn side<T: Real>(
    key: SurfaceKey,
    net: &NurbsSurface<f64>,
    row: bool,
    end: bool,
) -> EdgeCurveSpec<T> {
    let level = T::from_f64(if end { 1.0 } else { 0.0 });
    let (zero, one) = (T::zero(), T::one());
    let (curve, image) = if row {
        (
            geom_brep::boundary_iso_v(net, end).unwrap(),
            Pcurve::iso_row(level, (zero, one), (zero, one)),
        )
    } else {
        (
            geom_brep::boundary_iso_u(net, end).unwrap(),
            Pcurve::iso_column(level, (zero, one), (zero, one)),
        )
    };
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(curve)).fixture_at(Embed)),
        param_start: zero,
        param_end: one,
    }
}

/// The solid at the scalar `T`.
fn segment<T: Decide + AtRestPolicy>(net: &NurbsSurface<f64>) -> Body<T> {
    let p = |x: f64, y: f64, z: f64| Point3::new(x, y, z).map(T::from_f64);
    let (a0, b0) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
    let (a1, b1) = (p(1.0, 0.0, H), p(0.0, 1.0, H));
    let mut body = Body::<T>::new();
    let seed = body.mvfs(a0, FaceSense::ALONG).unwrap();
    let surface = Surface::Nurbs(Arc::new(net.clone())).fixture_at(Embed);
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface,
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let start = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let foot = body
        .mev(start, b0, side(key, net, true, false), tol())
        .unwrap();
    let floor = body
        .mef(
            chords(foot.he_minus, foot.he_plus),
            EdgeCurveSpec::line_between(b0, a0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let up_a = body
        .mev(fan(foot.he_plus), a1, side(key, net, false, false), tol())
        .unwrap();
    let up_b = body
        .mev(fan(floor.he_plus), b1, side(key, net, false, true), tol())
        .unwrap();
    let arc = body
        .mef(
            chords(up_a.he_minus, up_b.he_minus),
            side(key, net, true, true),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let flat = body
        .mef(
            chords(up_b.he_minus, arc.he_plus),
            EdgeCurveSpec::line_between(b1, a1),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let plane = |at: Point3<T>, n: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(at, n.map(T::from_f64), u.map(T::from_f64)),
    };
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let planes = body
        .set_face_surfaces_describing(
            vec![
                Rechart::new(plane(a0, -z, x), floor.face, FaceSense::ALONG),
                Rechart::new(plane(a1, z, x), seed.face, FaceSense::ALONG),
                Rechart::new(
                    plane(a0, Vec3::new(-s, -s, 0.0), z),
                    flat.face,
                    FaceSense::ALONG,
                ),
            ],
            &[],
            tol(),
        )
        .unwrap();
    // The chords, each the line its cap and the flat side meet in.
    for (edge, cap, from, to) in [
        (floor.edge, planes[0], b0, a0),
        (flat.edge, planes[1], b1, a1),
    ] {
        let mut spec = EdgeCurveSpec::line_between(from, to);
        spec.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(cap, planes[2]),
            selector: CurveSelector::Witness(from.lerp(to, T::from_f64(0.5))),
        };
        body.set_edge_curve(edge, spec, tol()).unwrap();
    }
    topo::mint_pcurves(&mut body, tol()).unwrap();
    body
}

/// The solid of the `(p, q)` wall finishes at `T`, and its volume's
/// certified enclosure holds the closed form, over less than `1e-5` m³.
/// The question asks for no wider a volume than that at any ε: the suites'
/// pinned resolution is a thousand ε, so at 1e-6 a millimetre of the
/// solid's boundary, which a volume a hundred times as wide meets.
fn holds<T>(scalar: &str, (p, q): (usize, usize), factor: [f64; 3])
where
    T: Decide + CertifiedPolicy<Finished = AtRestBody<T>> + CertifiedBounds,
{
    let at = format!("({p}, {q}) at {scalar}");
    let body = segment::<T>(&wall((p, q), factor)).finished(&at, tol());
    let resolution = topo::test_support::pinned_len(tol()).min(2e-6);
    let m = topo::mass_properties(&body, tol(), topo::test_support::resolution(resolution))
        .unwrap_or_else(|e| panic!("{at}: {e}"));
    let volume = m.enclosure.enclosure().volume.expect("a certified volume");
    let want = (core::f64::consts::FRAC_PI_4 - 0.5) * H;
    // The net's points and weights are rounded, a few ulps of a metre.
    let rounding = 1e-13;
    assert!(
        volume.lo() - rounding <= want && want <= volume.hi() + rounding,
        "{at}: {volume:?} misses {want}"
    );
    assert!(
        volume.hi() - volume.lo() < 1e-5,
        "{at}: {volume:?} is no reading"
    );
}

#[cfg(any())]
fn a_degree_13_and_a_degree_21_walls_solids_hold_their_volume() {
    for degree in [(2, 1), (13, 2), (21, 1)] {
        holds::<f64>("f64", degree, UNEVEN);
    }
}

/// [`a_degree_13_and_a_degree_21_walls_solids_hold_their_volume`] at
/// `Interval`.
#[cfg(any())]
fn at_interval_a_degree_13_and_a_degree_21_walls_solids_hold_their_volume() {
    for degree in [(13, 2), (21, 1)] {
        holds::<Interval>("Interval", degree, UNEVEN);
    }
}

/// The solid's area: the wall's quarter turn, the flat side's chord and the
/// two caps between them.
fn area() -> f64 {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};
    FRAC_PI_2 * H + SQRT_2 * H + 2.0 * (FRAC_PI_4 - 0.5)
}

/// **A claim is decided however wide the first reading leaves the area.** The
/// degree-5 wall whose weights differ by a factor of over a thousand. The
/// first reading of its caps' areas has no upper end, and the second leaves
/// them anything up to 10¹⁰ m², where what a move of ε changes the volume by
/// is up to ten times the volume at the default ε. The caps' fluxes are at
/// their floor from the start, so nothing but their areas is left to refine. A
/// claim a tenth of the volume either side of it is decided the way the volume
/// lies, within a sixteenth of a question's constant, and the area read holds
/// the closed form.
///
/// Red where a walk ranks its work by the fluxes' width alone: the volume is
/// known to `1e-10` at the end of the whole constant, and the claim is
/// undecided still.
fn a_wide_area_is_no_claims_end<T>(scalar: &str)
where
    T: Decide + CertifiedPolicy<Finished = AtRestBody<T>> + CertifiedBounds,
{
    use geom_core::Bounds as _;
    use topo::{Budget, Settle, SettleVerdict, Stop};
    let body = segment::<T>(&wall((5, 1), [1.0, 200.0, 0.01])).finished(scalar, tol());
    let volume = (core::f64::consts::FRAC_PI_4 - 0.5) * H;
    let budget = Budget::work(geom_brep::props::quad::KERNEL_QUESTION_WORK / 16);
    let first = topo::mass_properties(
        &body,
        tol(),
        topo::test_support::resolution(1e-3)
            .settle
            .within(Budget::readings(2.0)),
    );
    let wide = first.unwrap().enclosure.area_pad;
    assert!(wide > 1e6, "fixture, {scalar}: the area reads ± {wide}");
    for (share, holds) in [(0.9, false), (1.1, true)] {
        let settle = Settle::AtMost {
            bound: T::from_f64(share * volume),
            tolerance: T::from_f64(1e-3 * volume),
            name: geom_core::test_support::StandIn::Reading.erased(),
        };
        let read = topo::mass_properties(&body, tol(), settle.within(budget))
            .unwrap_or_else(|e| panic!("{scalar}, {share} of the volume: {e}"));
        assert_eq!(
            read.stop,
            Stop::Settled(SettleVerdict::Holds(holds)),
            "{scalar}: {share} of the volume"
        );
        let held = read.enclosure.area_bracket();
        let (lo, hi) = held.ends().expect("a certified area").pair();
        assert!(
            lo <= area() + 1e-12 && area() - 1e-12 <= hi,
            "{scalar}: {} outside [{lo}, {hi}]",
            area()
        );
        // At an ε whose move changes less, that area decides.
        let waits = tol().eps() * wide > 0.2 * volume;
        assert!(!waits || hi <= 0.1 * wide, "{scalar}: never refined: {hi}");
    }
}

#[cfg(any())]
fn a_claim_beside_a_wide_area_is_decided() {
    a_wide_area_is_no_claims_end::<f64>("f64");
    a_wide_area_is_no_claims_end::<Interval>("Interval");
}

/// **A volume is measured to its resolution however wide the area reads.**
/// A degree-5 wall whose weights differ by a factor of over a thousand: its
/// caps' areas first read as anything up to 10¹⁰ m², and a resolution metered
/// at the middle of that is met by a volume of `9.4 ± 19.9` for 0.57.
#[cfg(any())]
fn a_volume_beside_a_wide_area_is_measured_to_its_resolution() {
    holds::<f64>("f64, steep weights", (5, 1), [1.0, 200.0, 0.01]);
}

/// **A claim reads the whole volume, the wall's part with the closed
/// forms'**: on a solid that has both, a bound either side of the volume is
/// decided the way the volume lies. Red where the claim reads the closed
/// sum alone.
fn claims<T>(scalar: &str)
where
    T: Decide + CertifiedPolicy<Finished = AtRestBody<T>> + CertifiedBounds,
{
    use topo::{Settle, SettleVerdict, Stop};
    let body = segment::<T>(&wall((2, 1), UNEVEN)).finished(scalar, tol());
    let volume = (core::f64::consts::FRAC_PI_4 - 0.5) * H;
    let name = geom_core::test_support::StandIn::Reading.erased();
    let tolerance = T::from_f64(1e-3 * volume);
    for (share, most) in [(0.9, false), (1.1, true)] {
        let bound = T::from_f64(share * volume);
        for (settle, holds) in [
            (
                Settle::AtMost {
                    bound,
                    tolerance,
                    name,
                },
                most,
            ),
            (
                Settle::AtLeast {
                    bound,
                    tolerance,
                    name,
                },
                !most,
            ),
        ] {
            let read = topo::mass_properties(
                &body,
                tol(),
                settle.within(topo::test_support::pinned_budget()),
            )
            .unwrap_or_else(|e| panic!("{scalar}: {e}"));
            assert!(
                read.enclosure.quadrature.is_some(),
                "{scalar}: the wall is a quadrature's"
            );
            assert_eq!(
                read.stop,
                Stop::Settled(SettleVerdict::Holds(holds)),
                "{scalar}: {share} of the volume, asked at most: {}",
                holds == most
            );
        }
    }
}

/// **A claim at the volume itself is not settled by a wide enclosure**:
/// the volume lies between its two ends, whichever way it is asked. The
/// budget is one reading, so the ends are apart by more than a move of the
/// boundary changes. Red where the claim reads the enclosure's ends swapped.
fn is_undetermined_at_its_volume<T>(scalar: &str)
where
    T: Decide + CertifiedPolicy<Finished = AtRestBody<T>> + CertifiedBounds,
{
    use topo::{Settle, Stop};
    let body = segment::<T>(&wall((2, 1), UNEVEN)).finished(scalar, tol());
    let bound = T::from_f64((core::f64::consts::FRAC_PI_4 - 0.5) * H);
    let (tolerance, name) = (
        T::from_f64(0.0),
        geom_core::test_support::StandIn::Reading.erased(),
    );
    for settle in [
        Settle::AtMost {
            bound,
            tolerance,
            name,
        },
        Settle::AtLeast {
            bound,
            tolerance,
            name,
        },
    ] {
        let read = topo::mass_properties(&body, tol(), settle.within(topo::Budget::readings(1.0)));
        assert!(
            !matches!(&read, Ok(m) if matches!(m.stop, Stop::Settled(_))),
            "{scalar}: {:?}",
            read.map(|m| m.stop)
        );
    }
}

#[cfg(any())]
fn a_claim_beside_a_spline_wall_is_undetermined_at_its_volume() {
    is_undetermined_at_its_volume::<f64>("f64");
    is_undetermined_at_its_volume::<Interval>("Interval");
}

#[cfg(any())]
fn a_claim_beside_a_spline_wall_reads_the_whole_volume() {
    claims::<f64>("f64");
    claims::<Interval>("Interval");
}
fn ask(b: &AtRestBody<f64>, what: &str, s: topo::Settle<f64>, budget: topo::Budget) {
    let t = std::time::Instant::now();
    let (m, work) =
        geom_brep::props::quad::work_spent_by(|| topo::mass_properties(b, tol(), s.within(budget)));
    let ms = t.elapsed().as_secs_f64() * 1e3;
    match m {
        Ok(m) => println!(
            "{what}: {:?} V {:.10} ± {:.3e} A {:.6} ± {:.3e} work {work} {ms:.0} ms",
            m.stop,
            m.enclosure.volume,
            m.enclosure.volume_pad,
            m.enclosure.surface_area,
            m.enclosure.area_pad
        ),
        Err(e) => println!(
            "{what}: ERR {} work {work} {ms:.0} ms",
            format!("{e:?}").chars().take(330).collect::<String>()
        ),
    }
}
/// Review probe: `kestrel_walls P Q A B C SHARES RESOLUTIONS WORK`.
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let f = |k: usize| a[k].parse::<f64>().unwrap();
    let n = |k: usize| a[k].parse::<usize>().unwrap();
    let body = segment::<f64>(&wall((n(0), n(1)), [f(2), f(3), f(4)])).finished("k", tol());
    let v = (core::f64::consts::FRAC_PI_4 - 0.5) * H;
    let budget = topo::Budget::work(n(7));
    for s in a[5].split(',').filter(|s| !s.is_empty()) {
        let bound = v * s.parse::<f64>().unwrap();
        ask(
            &body,
            &format!("V <= {s} V0"),
            topo::Settle::AtMost {
                bound,
                tolerance: 0.0,
                name: geom_core::test_support::StandIn::Reading.erased(),
            },
            budget,
        );
    }
    for r in a[6].split(',').filter(|s| !s.is_empty()) {
        ask(
            &body,
            &format!("to {r}"),
            topo::Settle::Resolution(quantity::Length::from_meters(r.parse().unwrap())),
            budget,
        );
    }
}
